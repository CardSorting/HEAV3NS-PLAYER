// [LAYER: INFRASTRUCTURE]
//! Arbiter-Grade Silo Disaster Recovery Vault (`SiloDrVault` — parity with `HEAV3NS-MICRO`
//! `SovereignDrManager` ADR-0022, `< 200` lines, binary `.jsonb` only, `0` plain `.json`).
//!
//! Creates SHA-256 verified binary `.jsonb` backups of all character silos, scrubs backups with
//! forensic `.corrupt.<ts>` quarantine on tamper/damage, and recovers the latest verified backup.

use crate::domain::chronicle_types::{SiloDrBackupRecord, SiloDrScrubReport};
use crate::domain::errors::PlayerError;
use crate::infrastructure::silo_pool_support::{
    read_jsonb_with_bak_self_heal, write_atomic_jsonb_with_bak,
};
use crate::plumbing::crc32::{now_ms, sha256_hex};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const DR_CATALOG_FILENAME: &str = "catalog.jsonb";
const MAX_DR_BACKUPS: usize = 24;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct DrCatalog {
    records: Vec<SiloDrBackupRecord>,
}

pub struct SiloDrVault {
    root: Option<PathBuf>,
    mem_catalog: Mutex<DrCatalog>,
    mem_blobs: Mutex<BTreeMap<String, Vec<u8>>>,
    io_lock: Mutex<()>,
    seq_nonce: AtomicU64,
}

impl SiloDrVault {
    pub fn in_memory() -> Self {
        Self {
            root: None,
            mem_catalog: Mutex::new(DrCatalog::default()),
            mem_blobs: Mutex::new(BTreeMap::new()),
            io_lock: Mutex::new(()),
            seq_nonce: AtomicU64::new(1),
        }
    }

    pub fn open_persistent(data_dir: impl AsRef<Path>) -> Result<Self, PlayerError> {
        let dir = data_dir.as_ref().join("silos").join("_dr_backups");
        fs::create_dir_all(&dir)
            .map_err(|e| PlayerError::StorageIo(format!("create _dr_backups dir failed: {e}")))?;
        Ok(Self {
            root: Some(dir),
            mem_catalog: Mutex::new(DrCatalog::default()),
            mem_blobs: Mutex::new(BTreeMap::new()),
            io_lock: Mutex::new(()),
            seq_nonce: AtomicU64::new(1),
        })
    }

    fn write_atomic(dest: &Path, bytes: &[u8]) -> Result<(), PlayerError> {
        let tmp = dest.with_extension(format!("jsonb.tmp.{}", now_ms()));
        fs::write(&tmp, bytes)
            .map_err(|e| PlayerError::StorageIo(format!("dr write tmp failed: {e}")))?;
        fs::rename(&tmp, dest)
            .map_err(|e| PlayerError::StorageIo(format!("dr rename failed: {e}")))?;
        Ok(())
    }

    fn load_catalog_locked(&self) -> DrCatalog {
        if let Some(ref root) = self.root {
            let p = root.join(DR_CATALOG_FILENAME);
            read_jsonb_with_bak_self_heal::<DrCatalog>(&p).unwrap_or_default()
        } else {
            self.mem_catalog.lock().clone()
        }
    }

    fn save_catalog_locked(&self, cat: &DrCatalog) -> Result<(), PlayerError> {
        if let Some(ref root) = self.root {
            let _ = write_atomic_jsonb_with_bak(&root.join(DR_CATALOG_FILENAME), cat, "dr_catalog")?;
        } else {
            *self.mem_catalog.lock() = cat.clone();
        }
        Ok(())
    }

    pub fn create_backup(
        &self,
        label: &str,
        silo_count: usize,
        payload_bytes: &[u8],
    ) -> Result<SiloDrBackupRecord, PlayerError> {
        let _guard = self.io_lock.lock();
        let ts = now_ms();
        let nonce = self.seq_nonce.fetch_add(1, Ordering::Relaxed);
        let sha = sha256_hex(payload_bytes);
        let short_sha: String = sha.chars().take(8).collect();
        let backup_id = format!("dr-{ts}-{nonce}-{short_sha}");
        let filename = format!("{backup_id}.jsonb");

        if let Some(ref root) = self.root {
            Self::write_atomic(&root.join(&filename), payload_bytes)?;
        } else {
            self.mem_blobs
                .lock()
                .insert(filename.clone(), payload_bytes.to_vec());
        }

        let rec = SiloDrBackupRecord {
            backup_id,
            label: label.trim().to_string(),
            filename,
            byte_size: payload_bytes.len(),
            sha256: sha,
            silo_count,
            created_at_ms: ts,
        };
        let mut cat = self.load_catalog_locked();
        cat.records.push(rec.clone());
        while cat.records.len() > MAX_DR_BACKUPS {
            let old = cat.records.remove(0);
            if let Some(ref root) = self.root {
                let _ = fs::remove_file(root.join(&old.filename));
            } else {
                self.mem_blobs.lock().remove(&old.filename);
            }
        }
        self.save_catalog_locked(&cat)?;
        Ok(rec)
    }

    fn read_blob_locked(&self, filename: &str) -> Option<Vec<u8>> {
        if let Some(ref root) = self.root {
            fs::read(root.join(filename)).ok()
        } else {
            self.mem_blobs.lock().get(filename).cloned()
        }
    }

    pub fn scrub_backups(&self) -> Result<SiloDrScrubReport, PlayerError> {
        let _guard = self.io_lock.lock();
        let cat = self.load_catalog_locked();
        let mut verified = 0usize;
        let mut corrupted = 0usize;
        let mut quarantined = Vec::new();

        for rec in &cat.records {
            match self.read_blob_locked(&rec.filename) {
                Some(bytes) if sha256_hex(&bytes) == rec.sha256 => {
                    verified += 1;
                }
                _ => {
                    corrupted += 1;
                    if let Some(ref root) = self.root {
                        let p = root.join(&rec.filename);
                        if p.exists() {
                            let q = p.with_extension(format!("jsonb.corrupt.{}", now_ms()));
                            let _ = fs::rename(&p, &q);
                            quarantined.push(q.to_string_lossy().to_string());
                        }
                    }
                }
            }
        }

        Ok(SiloDrScrubReport {
            total_backups: cat.records.len(),
            verified_backups: verified,
            corrupted_backups: corrupted,
            quarantined_files: quarantined,
            healthy: corrupted == 0,
        })
    }

    pub fn recover_latest_verified(&self) -> Result<(SiloDrBackupRecord, Vec<u8>), PlayerError> {
        let _guard = self.io_lock.lock();
        let cat = self.load_catalog_locked();
        for rec in cat.records.iter().rev() {
            if let Some(bytes) = self.read_blob_locked(&rec.filename) {
                if sha256_hex(&bytes) == rec.sha256 {
                    return Ok((rec.clone(), bytes));
                }
            }
        }
        Err(PlayerError::StorageIo(
            "DR_NO_VERIFIED_BACKUP: No SHA-256 verified silo DR backup available".into(),
        ))
    }
}

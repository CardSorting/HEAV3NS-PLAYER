// [LAYER: INFRASTRUCTURE]
//! Binary-only CRC32-sealed WAL replay ledger (`.hplr`, zero plain `.json` files on disk).

use crate::domain::errors::PlayerError;
use crate::domain::interfaces::IReplayLedger;
use crate::domain::replay_types::{ReplayTickRecord, WAL_KIND_TICK};
use crate::plumbing::binary_wal_codec::{
    decode_wal_stream, encode_wal_frame, RawWalFrame, WalReplayOutcome,
};
use crate::plumbing::crc32::now_ms;
use parking_lot::Mutex;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

pub struct BinaryReplayLedger {
    data_dir: PathBuf,
    wal_path: PathBuf,
    seq: AtomicU64,
    write_lock: Mutex<()>,
}

#[derive(Debug, Clone)]
pub struct WalRecoveryReport {
    pub recovered_frames: usize,
    pub dropped_tail_bytes: usize,
    pub valid_bytes: usize,
    pub clean: bool,
}

impl BinaryReplayLedger {
    pub fn open(data_dir: impl AsRef<Path>) -> Result<(Self, WalRecoveryReport), PlayerError> {
        let dir = data_dir.as_ref().to_path_buf();
        fs::create_dir_all(&dir)
            .map_err(|e| PlayerError::StorageIo(format!("create_dir_all failed: {e}")))?;
        let wal_path = dir.join("replay.hplr");

        let mut report = WalRecoveryReport {
            recovered_frames: 0,
            dropped_tail_bytes: 0,
            valid_bytes: 0,
            clean: true,
        };
        let mut next_seq = 0u64;

        if wal_path.exists() {
            let bytes = fs::read(&wal_path)
                .map_err(|e| PlayerError::StorageIo(format!("read wal failed: {e}")))?;
            match decode_wal_stream(&bytes) {
                WalReplayOutcome::Clean {
                    frames,
                    valid_bytes,
                } => {
                    next_seq = frames.last().map(|f| f.seq).unwrap_or(0);
                    report.recovered_frames = frames.len();
                    report.valid_bytes = valid_bytes;
                }
                WalReplayOutcome::TornTailRecovered {
                    frames,
                    valid_bytes,
                    dropped_tail_bytes,
                } => {
                    let file = OpenOptions::new()
                        .write(true)
                        .open(&wal_path)
                        .map_err(|e| PlayerError::StorageIo(format!("truncate open failed: {e}")))?;
                    file.set_len(valid_bytes as u64)
                        .map_err(|e| PlayerError::StorageIo(format!("truncate set_len failed: {e}")))?;
                    file.sync_all()
                        .map_err(|e| PlayerError::StorageIo(format!("truncate sync failed: {e}")))?;
                    next_seq = frames.last().map(|f| f.seq).unwrap_or(0);
                    report.recovered_frames = frames.len();
                    report.valid_bytes = valid_bytes;
                    report.dropped_tail_bytes = dropped_tail_bytes;
                    report.clean = false;
                }
                WalReplayOutcome::CorruptMidStream { offset, reason } => {
                    return Err(PlayerError::WalCorruption(format!(
                        "Mid-stream WAL corruption at byte {offset}: {reason}"
                    )));
                }
            }
        } else {
            let _ = File::create(&wal_path)
                .map_err(|e| PlayerError::StorageIo(format!("create wal failed: {e}")))?;
        }

        Ok((
            Self {
                data_dir: dir,
                wal_path,
                seq: AtomicU64::new(next_seq),
                write_lock: Mutex::new(()),
            },
            report,
        ))
    }

    pub fn wal_path(&self) -> &Path {
        &self.wal_path
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub fn read_all_frames(&self) -> Result<Vec<RawWalFrame>, PlayerError> {
        let _guard = self.write_lock.lock();
        let bytes = fs::read(&self.wal_path)
            .map_err(|e| PlayerError::StorageIo(format!("read_all_frames failed: {e}")))?;
        match decode_wal_stream(&bytes) {
            WalReplayOutcome::Clean { frames, .. }
            | WalReplayOutcome::TornTailRecovered { frames, .. } => Ok(frames),
            WalReplayOutcome::CorruptMidStream { offset, reason } => Err(PlayerError::WalCorruption(
                format!("Corrupt WAL at byte {offset}: {reason}"),
            )),
        }
    }
}

fn encode_tick_binary(rec: &ReplayTickRecord) -> Vec<u8> {
    let mut out = Vec::with_capacity(112);
    out.extend_from_slice(&rec.tick.to_le_bytes());
    write_str(&mut out, &rec.persona_id);
    write_str(&mut out, &rec.hero_id);
    write_str(&mut out, &rec.model_id);
    write_str(&mut out, &rec.world_key);
    for c in rec.pos {
        out.extend_from_slice(&c.to_le_bytes());
    }
    write_str(&mut out, &rec.active_pose);
    write_str(&mut out, &rec.emotion);
    out.push(rec.move_x as u8);
    let flags = (u8::from(rec.spoke_public))
        | (u8::from(rec.whispered) << 1)
        | (u8::from(rec.emoted) << 2);
    out.push(flags);
    out.extend_from_slice(&rec.reflex_latency_us.to_le_bytes());
    out
}

fn write_str(out: &mut Vec<u8>, s: &str) {
    let bytes = s.as_bytes();
    let len = bytes.len().min(u16::MAX as usize) as u16;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(&bytes[..len as usize]);
}

fn count_json_files_recursive(dir: &Path) -> Result<usize, PlayerError> {
    let mut count = 0usize;
    let entries = fs::read_dir(dir)
        .map_err(|e| PlayerError::StorageIo(format!("read_dir failed: {e}")))?;
    for entry in entries {
        let entry = entry.map_err(|e| PlayerError::StorageIo(format!("dir entry error: {e}")))?;
        let path = entry.path();
        if path.is_dir() {
            count += count_json_files_recursive(&path)?;
        } else if path
            .extension()
            .and_then(|s| s.to_str())
            .map(|ext| ext.eq_ignore_ascii_case("json"))
            .unwrap_or(false)
        {
            count += 1;
        }
    }
    Ok(count)
}

impl IReplayLedger for BinaryReplayLedger {
    fn append_tick(&self, record: &ReplayTickRecord) -> Result<u64, PlayerError> {
        let payload = encode_tick_binary(record);
        self.append_event(WAL_KIND_TICK, &payload)
    }

    fn append_event(&self, kind: u16, bytes: &[u8]) -> Result<u64, PlayerError> {
        let _guard = self.write_lock.lock();
        let next_seq = self.seq.fetch_add(1, Ordering::SeqCst) + 1;
        let frame = encode_wal_frame(kind, next_seq, now_ms(), bytes)
            .map_err(PlayerError::WalCorruption)?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.wal_path)
            .map_err(|e| PlayerError::StorageIo(format!("open wal append failed: {e}")))?;
        file.write_all(&frame)
            .map_err(|e| PlayerError::StorageIo(format!("write wal frame failed: {e}")))?;
        Ok(next_seq)
    }

    fn frame_count(&self) -> u64 {
        self.seq.load(Ordering::Relaxed)
    }

    fn audit_zero_plain_json(&self) -> Result<usize, PlayerError> {
        count_json_files_recursive(&self.data_dir)
    }
}

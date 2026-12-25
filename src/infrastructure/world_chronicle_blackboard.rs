// [LAYER: INFRASTRUCTURE]
//! Shared Strictly-Public World Chronicle Blackboard (`G15`–`G18` parity with `HEAV3NS-MICRO`
//! `WorkspaceBlackboard`, `< 200` lines, binary `.jsonb` persistence, `0` plain `.json`).
//!
//! Guarantees:
//!   - Strictly public town events & milestone announcements (whispers & inner monologues forbidden)
//!   - Guarded by `TITAN-FIREWALL` + `DeterministicSecretRedactor`
//!   - Monotonic `epoch` cursor so each character silo reads ONLY incremental deltas since its last turn.

use crate::domain::chronicle_types::{WorldChronicleDelta, WorldChronicleEntry};
use crate::domain::errors::PlayerError;
use crate::domain::interfaces::IWorldChronicleBlackboard;
use crate::plumbing::crc32::now_ms;
use crate::plumbing::silo_memory_math::inspect_and_sanitize_memory_text;
use meow_joy::plumbing::jsonb::{decode_jsonb_or_json, encode_jsonb_document};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const MAX_CHRONICLE_ENTRIES: usize = 128;
const CHRONICLE_FILENAME: &str = "world_chronicle.jsonb";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PersistedChronicle {
    epoch: u64,
    entries: Vec<WorldChronicleEntry>,
}

pub struct WorldChronicleBlackboard {
    state: Mutex<PersistedChronicle>,
    store_path: Option<PathBuf>,
}

impl WorldChronicleBlackboard {
    pub fn in_memory() -> Self {
        Self {
            state: Mutex::new(PersistedChronicle::default()),
            store_path: None,
        }
    }

    pub fn open_persistent(data_dir: impl AsRef<Path>) -> Result<Self, PlayerError> {
        let dir = data_dir.as_ref().join("silos");
        fs::create_dir_all(&dir)
            .map_err(|e| PlayerError::StorageIo(format!("create chronicle dir failed: {e}")))?;
        let path = dir.join(CHRONICLE_FILENAME);
        let initial = if path.exists() {
            fs::read(&path)
                .ok()
                .and_then(|b| decode_jsonb_or_json::<PersistedChronicle>(&b).ok())
                .unwrap_or_default()
        } else {
            PersistedChronicle::default()
        };
        Ok(Self {
            state: Mutex::new(initial),
            store_path: Some(path),
        })
    }

    fn persist_locked(&self, snap: &PersistedChronicle) -> Result<(), PlayerError> {
        let Some(ref path) = self.store_path else {
            return Ok(());
        };
        let (bytes, _) = encode_jsonb_document(snap)
            .map_err(|e| PlayerError::StorageIo(format!("chronicle JSONB encode failed: {e}")))?;
        let tmp = path.with_extension(format!("jsonb.tmp.{}", now_ms()));
        fs::write(&tmp, &bytes)
            .map_err(|e| PlayerError::StorageIo(format!("chronicle tmp write failed: {e}")))?;
        fs::rename(&tmp, path)
            .map_err(|e| PlayerError::StorageIo(format!("chronicle rename failed: {e}")))?;
        Ok(())
    }
}

impl IWorldChronicleBlackboard for WorldChronicleBlackboard {
    fn current_epoch(&self) -> u64 {
        self.state.lock().epoch
    }

    fn post_public_event(
        &self,
        author_persona_id: &str,
        world_key: &str,
        category: &str,
        title: &str,
        summary: &str,
    ) -> Result<WorldChronicleEntry, PlayerError> {
        let lower_cat = category.trim().to_ascii_lowercase();
        if lower_cat.contains("whisper") || lower_cat.contains("monologue") || lower_cat.contains("secret") {
            return Err(PlayerError::PostureDenied(format!(
                "CHRONICLE_PUBLIC_ONLY: category '{category}' cannot be posted to shared World Chronicle"
            )));
        }
        let insp_title = inspect_and_sanitize_memory_text(title);
        let insp_summary = inspect_and_sanitize_memory_text(summary);
        if insp_title.blocked || insp_summary.blocked {
            return Err(PlayerError::Validation(
                "TITAN_FIREWALL_CHRONICLE_BLOCK: unsafe content rejected from World Chronicle"
                    .into(),
            ));
        }

        let mut st = self.state.lock();
        st.epoch = st.epoch.saturating_add(1);
        let entry = WorldChronicleEntry {
            id: format!("chron-e{}", st.epoch),
            epoch: st.epoch,
            author_persona_id: author_persona_id.to_string(),
            world_key: world_key.to_string(),
            category: category.trim().to_string(),
            title: insp_title.sanitized_text,
            summary: insp_summary.sanitized_text,
            timestamp_ms: now_ms(),
        };
        if st.entries.len() >= MAX_CHRONICLE_ENTRIES {
            st.entries.remove(0);
        }
        st.entries.push(entry.clone());
        self.persist_locked(&st)?;
        Ok(entry)
    }

    fn read_delta_since(&self, since_epoch: u64, max_entries: usize) -> WorldChronicleDelta {
        let st = self.state.lock();
        let fresh: Vec<WorldChronicleEntry> = st
            .entries
            .iter()
            .filter(|e| e.epoch > since_epoch)
            .rev()
            .take(max_entries.clamp(1, 16))
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let rendered = if fresh.is_empty() {
            String::new()
        } else {
            let bullets: Vec<String> = fresh
                .iter()
                .map(|e| format!("e{}[{}|{}]: {} — {}", e.epoch, e.world_key, e.category, e.title, e.summary))
                .collect();
            format!(
                "[WORLD CHRONICLE DELTA e{}->e{}] {}",
                since_epoch,
                st.epoch,
                bullets.join(" | ")
            )
        };
        WorldChronicleDelta {
            from_epoch: since_epoch,
            current_epoch: st.epoch,
            entries: fresh,
            rendered_anchor: rendered,
        }
    }

    fn list_entries(&self) -> Vec<WorldChronicleEntry> {
        self.state.lock().entries.clone()
    }
}

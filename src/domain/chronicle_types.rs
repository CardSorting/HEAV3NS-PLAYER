// [LAYER: DOMAIN]
//! Shared Public World Chronicle Blackboard (`G15`–`G18` parity) & Arbiter Silo Disaster
//! Recovery (`ADR-0022` parity) domain contracts (0% I/O, 0 `.unwrap()`).

use serde::{Deserialize, Serialize};

/// Single strictly-public town lore fact or milestone announcement posted to the World Chronicle.
/// Private whispers and character inner monologues are NEVER allowed on the shared chronicle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldChronicleEntry {
    pub id: String,
    pub epoch: u64,
    pub author_persona_id: String,
    pub world_key: String,
    pub category: String,
    pub title: String,
    pub summary: String,
    pub timestamp_ms: u64,
}

/// Incremental delta read by a single character silo since its own `last_chronicle_epoch` cursor,
/// preserving Modal `HEAV3NS-FLOW` FP8 KV prefix stability (`G15`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorldChronicleDelta {
    pub from_epoch: u64,
    pub current_epoch: u64,
    pub entries: Vec<WorldChronicleEntry>,
    pub rendered_anchor: String,
}

/// Metadata record for a SHA-256 verified binary `.jsonb` Silo Disaster Recovery backup (`ADR-0022`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiloDrBackupRecord {
    pub backup_id: String,
    pub label: String,
    pub filename: String,
    pub byte_size: usize,
    pub sha256: String,
    pub silo_count: usize,
    pub created_at_ms: u64,
}

/// Result of scrubbing all binary `.jsonb` DR backups against their stored SHA-256 digests.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SiloDrScrubReport {
    pub total_backups: usize,
    pub verified_backups: usize,
    pub corrupted_backups: usize,
    pub quarantined_files: Vec<String>,
    pub healthy: bool,
}

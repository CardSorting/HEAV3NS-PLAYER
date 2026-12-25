// [LAYER: DOMAIN]
//! Binary WAL replay records, rewind checkpoint metadata, and social session summary contracts (0% I/O).

use crate::domain::harness_types::{RoleplayPosture, SocialStance};
use crate::domain::persona_types::EmergenceReport;
use serde::{Deserialize, Serialize};

pub const WAL_KIND_TICK: u16 = 1;
pub const WAL_KIND_ROLEPLAY_TURN: u16 = 2;
pub const WAL_KIND_SPATIAL_UI: u16 = 3;
pub const WAL_KIND_REWIND: u16 = 4;
pub const WAL_KIND_SCENE_END: u16 = 5;
pub const WAL_KIND_SOCIAL_LEGION: u16 = 6;
pub const WAL_KIND_PENCIL_PREVIEW: u16 = 7;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplayTickRecord {
    pub tick: u64,
    pub persona_id: String,
    pub hero_id: String,
    pub model_id: String,
    pub world_key: String,
    pub pos: [f32; 3],
    pub active_pose: String,
    pub emotion: String,
    pub move_x: i8,
    pub spoke_public: bool,
    pub whispered: bool,
    pub emoted: bool,
    pub stance: SocialStance,
    pub posture: RoleplayPosture,
    pub reflex_latency_us: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewindCheckpointSummary {
    pub snapshot_id: String,
    pub frame_index: u64,
    pub timestamp_ms: u64,
    pub world_key: String,
    pub inhabitant_count: usize,
    pub message_count: usize,
    pub memory_count: usize,
    pub arena_used_bytes: usize,
    #[serde(default)]
    pub state_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialSceneSummary {
    pub session_id: String,
    pub world_key: String,
    pub story_title: String,
    pub total_ticks: u64,
    pub persona_turns_executed: u32,
    pub human_yields: u32,
    pub avg_reflex_latency_us: f64,
    pub p99_reflex_latency_us: u64,
    pub wal_frames_written: u64,
    pub telemetry_emergence_score: f64,
    pub emergence: EmergenceReport,
}

// [LAYER: DOMAIN]
//! Pure domain contracts for native `HEAV3NS-CLIENT` Roleplay + `HEAV3NS-MICRO` methodologies (0% I/O):
//!   - 4-Scout Parallel Social Legion (`SocialScoutInsight`, `SocialLegionBrief`)
//!   - Pencil-First Roleplay Draft Preview (`RoleplayPencilDraft`, `RoleplayPencilPreviewReport`)
//!   - Outcome-Verified CUA Batch Settlement (`CuaBatchStep`, `CuaBatchOutcomeReport`, `StateDeltaProof`)
//!   - True SHA-256 Rewind Restore (`RewindRestoreResult`)
//!   - Headless Elsword KNC Social Wire Verification (`KncSocialWireReport`)

use crate::domain::action_types::SpatialUiRequest;
use crate::domain::harness_types::SocialStance;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialScoutInsight {
    pub scout_name: String,
    pub recommended_stance: SocialStance,
    pub confidence: f32,
    pub suggested_partner: Option<String>,
    pub suggested_pose: Option<String>,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SocialLegionBrief {
    pub persona_id: String,
    pub display_name: String,
    pub world_key: String,
    pub room_mood: String,
    pub fused_stance: SocialStance,
    pub suggested_partner: Option<String>,
    pub suggested_pose: Option<String>,
    pub specialist_insights: Vec<SocialScoutInsight>,
    pub fused_summary: String,
    pub elapsed_us: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleplayPencilDraft {
    pub persona_id: String,
    #[serde(default)]
    pub say: Option<String>,
    #[serde(default)]
    pub emote_action: Option<String>,
    #[serde(default)]
    pub whisper_to: Option<String>,
    #[serde(default)]
    pub whisper_text: Option<String>,
    #[serde(default)]
    pub pose_id: Option<String>,
    #[serde(default)]
    pub move_x: i8,
    #[serde(default = "default_walk_ticks")]
    pub walk_ticks: u32,
}

fn default_walk_ticks() -> u32 {
    12
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleplayPencilPreviewReport {
    pub persona_id: String,
    pub display_name: String,
    pub hero_id: String,
    pub world_key: String,
    pub lexical_novelty: f32,
    pub repetition_risk: bool,
    pub pose_valid: bool,
    pub simulated_end_pos: [f32; 3],
    pub warnings: Vec<String>,
    pub safe_to_speak: bool,
    pub preview_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CuaBatchStep {
    pub request: SpatialUiRequest,
    #[serde(default)]
    pub stop_on_noop: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateDeltaProof {
    pub before_digest: String,
    pub after_digest: String,
    pub state_changed: bool,
    pub modal_transitioned: bool,
    pub som_ids_invalidated: bool,
    pub signals: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CuaBatchStepOutcome {
    pub step_index: usize,
    pub canonical_target_key: String,
    pub deduplicated: bool,
    pub outcome_class: String,
    pub flow_guard_status: String,
    pub micro_verdict: String,
    pub delta_proof: StateDeltaProof,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CuaBatchOutcomeReport {
    pub total_steps: usize,
    pub executed_steps: usize,
    pub useful_steps: usize,
    pub neutral_steps: usize,
    pub wasteful_steps: usize,
    pub verified_transitions: usize,
    pub som_ids_invalidated: bool,
    pub halted_early: bool,
    pub halt_reason: Option<String>,
    pub steps: Vec<CuaBatchStepOutcome>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewindRestoreResult {
    pub snapshot_id: String,
    pub restored_frame_index: u64,
    pub state_sha256: String,
    pub restored_memory_count: usize,
    pub arena_allocated_bytes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KncSocialWireReport {
    pub sa_handshake_spi: Option<u16>,
    pub tcp_connect_frame_bytes: usize,
    pub tcp_verify_account_bytes: usize,
    pub tcp_enter_village_bytes: usize,
    pub tcp_public_chat_bytes: usize,
    pub tcp_whisper_chat_bytes: usize,
    pub udp_nat_echo_bytes: usize,
    pub udp_town_pose_broadcast_bytes: usize,
    pub udp_loopback_decoded_unit_uid: Option<i64>,
    pub all_checks_passed: bool,
}

// [LAYER: DOMAIN]
//! Social Action Frames, Peaceful Elsword Town Keyboard Dispatch (Zero Combat Keys!), and Spatial UI Receipts (0% I/O).

use crate::domain::harness_types::{RoleplayPosture, SocialStance};
use crate::plumbing::roleplay_catalog::RoleplayMood;
use elsword_client_core::client_session::PlayerInput;
use serde::{Deserialize, Serialize};

/// Authentic peaceful Elsword town/roleplay control dispatch (NEVER emits `KeyZ`, `KeyX`, skills, or awakening).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ElswordSocialDispatch {
    pub hold_codes: Vec<String>,
    pub tap_codes: Vec<String>,
    #[serde(default)]
    pub chat_line: Option<String>,
    #[serde(default)]
    pub emote_action: Option<String>,
    #[serde(default)]
    pub whisper_to: Option<String>,
    #[serde(default)]
    pub whisper_text: Option<String>,
    #[serde(default)]
    pub pose_id: Option<String>,
    #[serde(default)]
    pub travel_world_slug: Option<String>,
    #[serde(default)]
    pub roll_fate_dice: bool,
    #[serde(default)]
    pub pick_story_choice: Option<usize>,
    #[serde(default)]
    pub change_mood: Option<RoleplayMood>,
}

impl ElswordSocialDispatch {
    /// Translates peaceful 2.5D locomotion `PlayerInput` into authentic `HEAV3NS-CLIENT` movement keys.
    pub fn from_locomotion(input: &PlayerInput) -> Self {
        let mut hold_codes = Vec::new();
        let mut tap_codes = Vec::new();

        if input.move_x < 0 {
            hold_codes.push("ArrowLeft".to_string());
            if input.sprint {
                hold_codes.push("ShiftLeft".to_string());
            }
        } else if input.move_x > 0 {
            hold_codes.push("ArrowRight".to_string());
            if input.sprint {
                hold_codes.push("ShiftLeft".to_string());
            }
        }

        if input.drop_down {
            hold_codes.push("ArrowDown".to_string());
            tap_codes.push("ArrowUp".to_string());
        } else if input.jump {
            tap_codes.push("ArrowUp".to_string());
        }

        Self {
            hold_codes,
            tap_codes,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpatialUiRequest {
    pub target_id: Option<String>,
    pub som_id: Option<u32>,
    pub action: String,
    pub value: Option<String>,
    pub goal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpatialUiReceipt {
    pub allowed: bool,
    pub grounded_target_id: Option<String>,
    pub micro_verdict: String,
    pub flow_guard_status: String,
    pub state_delta_verified: bool,
    pub elapsed_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerActionFrame {
    pub tick: u64,
    pub persona_id: String,
    pub display_name: String,
    pub model_id: String,
    pub input: PlayerInput,
    pub social: ElswordSocialDispatch,
    pub stance: SocialStance,
    pub emotion: String,
    pub posture: RoleplayPosture,
    pub reflex_reason: String,
    pub human_yielded: bool,
    pub reflex_latency_us: u64,
    pub wal_seq: Option<u64>,
}

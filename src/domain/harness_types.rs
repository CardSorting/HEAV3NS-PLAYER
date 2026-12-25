// [LAYER: DOMAIN]
//! 5-Stop Social Roleplay Posture, Social Stances, Directives, and Modal/Flow Telemetry (0% I/O).

use crate::plumbing::roleplay_catalog::RoleplayMood;
use serde::{Deserialize, Serialize};

/// 5-Stop Social Autonomy Dial inspired by `HEAV3NS-MICRO` `ExecutionPosture`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoleplayPosture {
    /// Observe inhabitants & record emergence telemetry/WAL only; emit zero chat or movement.
    ObserveOnly,
    /// Draft persona lines & emotes in pencil preview without dispatching live chat or movement.
    WhisperDraft,
    /// Allow 2.5D town locomotion, poses, and emotes, but hold public chat and whispers.
    EmoteAndWander,
    /// Full in-character roleplay: public chat, `/me` emotes, `/w` whispers, poses, dice rolls, story choices, town locomotion.
    RoleplayActive,
    /// Full autonomous world inhabitation including Elrios cross-world portal travel & room mood shifts (always 0ms human-yield!).
    WorldAutonomous,
}

impl Default for RoleplayPosture {
    fn default() -> Self {
        Self::RoleplayActive
    }
}

impl RoleplayPosture {
    pub fn allows_movement(self) -> bool {
        matches!(
            self,
            Self::EmoteAndWander | Self::RoleplayActive | Self::WorldAutonomous
        )
    }

    pub fn allows_chat(self) -> bool {
        matches!(self, Self::RoleplayActive | Self::WorldAutonomous)
    }

    pub fn allows_spatial_ui(self) -> bool {
        matches!(
            self,
            Self::EmoteAndWander | Self::RoleplayActive | Self::WorldAutonomous
        )
    }

    pub fn allows_world_travel(self) -> bool {
        matches!(self, Self::WorldAutonomous)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SocialStance {
    GreetAndApproach,
    ActiveBanter,
    QuietListen,
    WhisperConspire,
    PerformEmote,
    WanderExplore,
    StoryNarrate,
    PortalTravel,
    IdleObserve,
}

impl Default for SocialStance {
    fn default() -> Self {
        Self::ActiveBanter
    }
}

/// Telemetry returned by `HEAV3NS-FLOW` (local or Modal RTX-PRO-6000 `Muse-Glimmer-1.5-30B`) per RP turn.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FlowInferenceTelemetry {
    pub run_id: Option<String>,
    pub shard_id: Option<String>,
    pub model: String,
    pub cache_hit: bool,
    pub coalesced_single_flight: bool,
    pub prompt_tokens: u64,
    pub cached_tokens: u64,
    pub completion_tokens: u64,
    pub ttft_ms: Option<u64>,
    pub output_tps: Option<f64>,
    pub roundtrip_ms: u64,
    pub continuation_id: Option<String>,
    pub vision_attached: bool,
    pub used_tool_call: bool,
    pub is_modal_endpoint: bool,
}

/// Live health, shard, KV-cache, and Modal readiness snapshot for the configured `HEAV3NS-FLOW` gateway.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FlowGatewayStatus {
    pub base_url: String,
    pub is_modal_endpoint: bool,
    pub model: String,
    pub reasoning_effort: String,
    pub healthy: bool,
    pub ready: bool,
    pub models_count: usize,
    pub shards_count: usize,
    pub kv_cache_available: bool,
    pub live_calls: u64,
    pub fallback_calls: u64,
    pub total_cached_tokens: u64,
    pub last_run_id: Option<String>,
    pub last_ttft_ms: Option<u64>,
    pub last_output_tps: Option<f64>,
}

/// Structured roleplay intention emitted by a persona via Modal `HEAV3NS-FLOW` (or offline persona synthesizer).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoleplayDirective {
    pub persona_id: String,
    pub model_id: String,
    pub stance: SocialStance,
    pub emotion: String,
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
    pub approach_target: Option<String>,
    #[serde(default)]
    pub roll_fate_dice: bool,
    #[serde(default)]
    pub pick_story_choice: Option<usize>,
    #[serde(default)]
    pub change_mood: Option<RoleplayMood>,
    #[serde(default)]
    pub travel_to_world: Option<String>,
    #[serde(default)]
    pub internal_thought: String,
    pub source: String,
    pub issued_at_ms: u64,
    pub ttl_ms: u64,
    #[serde(default)]
    pub inference: Option<FlowInferenceTelemetry>,
}

impl Default for RoleplayDirective {
    fn default() -> Self {
        Self {
            persona_id: "persona_elsword".to_string(),
            model_id: "meta-models/Muse-Glimmer-1.5-30B-NVFP4".to_string(),
            stance: SocialStance::QuietListen,
            emotion: "curious".to_string(),
            say: None,
            emote_action: None,
            whisper_to: None,
            whisper_text: None,
            pose_id: Some("idle".to_string()),
            approach_target: None,
            roll_fate_dice: false,
            pick_story_choice: None,
            change_mood: None,
            travel_to_world: None,
            internal_thought: "Taking in the lantern light and nearby travelers.".to_string(),
            source: "local-default".to_string(),
            issued_at_ms: 0,
            ttl_ms: 4_000,
            inference: None,
        }
    }
}

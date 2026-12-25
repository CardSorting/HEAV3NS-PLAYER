// [LAYER: DOMAIN]
//! Grounded Living-World Observation Contracts unifying `elsword-client-core` 2.5D LineMap poses,
//! inhabiting personas/NPCs/remote players, chat streams, story rooms, and WebGL2 vision (0% I/O).

use crate::domain::persona_types::ChatMessageRecord;
use crate::plumbing::roleplay_catalog::{RoleplayMood, RoleplayTheme};
use elsword_client_core::client_session::PlayerPose;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InhabitantObservation {
    pub id: String,
    pub display_name: String,
    pub hero_id: String,
    pub class_title: String,
    pub model_id: String,
    pub is_human: bool,
    pub is_npc: bool,
    pub pos: [f32; 3],
    pub is_right: bool,
    pub active_pose: String,
    pub emotion: String,
    #[serde(default)]
    pub last_bubble_text: Option<String>,
    pub affinity_toward_self: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HudElementObservation {
    pub id: String,
    pub som_id: u32,
    pub role: String,
    pub label: String,
    pub bounds: [i32; 4],
    pub enabled: bool,
    pub focused: bool,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldObservation {
    pub tick: u64,
    pub timestamp_ms: u64,
    pub session_id: String,
    pub persona_id: String,
    pub display_name: String,
    pub hero_id: String,
    pub model_id: String,
    pub world_key: String,
    pub story_title: String,
    pub story_scenario: String,
    pub story_theme: RoleplayTheme,
    pub room_mood: RoleplayMood,
    pub story_chapter: u32,
    pub active_choices: Vec<String>,
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub pose: PlayerPose,
    pub active_pose_id: String,
    pub current_emotion: String,
    pub inhabitants: Vec<InhabitantObservation>,
    pub recent_chat: Vec<ChatMessageRecord>,
    pub hud_elements: Vec<HudElementObservation>,
    pub active_modal: Option<String>,
    pub human_input_detected: bool,
    pub stage_min_x: f32,
    pub stage_max_x: f32,
    #[serde(default)]
    pub nearby_portal_target: Option<String>,
    /// Optional throttled JPEG/WebP data URL captured from `HEAV3NS-CLIENT` WebGL2 canvas
    /// so Modal `Muse-Glimmer-1.5-30B-NVFP4` sees outfits, poses, lighting moods & nearby travelers.
    #[serde(default)]
    pub screenshot_data_url: Option<String>,
}

impl WorldObservation {
    /// Finds the nearest other inhabitant (human, AI persona, or town NPC) along the 2.5D rail.
    pub fn nearest_inhabitant(&self) -> Option<&InhabitantObservation> {
        self.inhabitants
            .iter()
            .filter(|other| other.id != self.persona_id)
            .min_by(|a, b| {
                let da = (a.pos[0] - self.pose.pos[0]).abs() + (a.pos[1] - self.pose.pos[1]).abs();
                let db = (b.pos[0] - self.pose.pos[0]).abs() + (b.pos[1] - self.pose.pos[1]).abs();
                da.total_cmp(&db)
            })
    }

    pub fn find_inhabitant(&self, name_or_id: &str) -> Option<&InhabitantObservation> {
        let q = name_or_id.trim().to_ascii_lowercase();
        self.inhabitants.iter().find(|i| {
            i.id.to_ascii_lowercase() == q
                || i.display_name.to_ascii_lowercase() == q
                || i.hero_id.to_ascii_lowercase() == q
        })
    }
}

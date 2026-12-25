// [LAYER: DOMAIN]
//! Persona, Relationship Graph, Chat/Chronicle, and Cross-Model Emergence Observatory Contracts (0% I/O).

use crate::personas::blueprint::{
    BehavioralPriors, PairwiseBondSeed, PersonaBlueprint, SpeechRegister,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Full inhabiting AI persona attached to a `HEAV3NS-CLIENT` hero & a specific LLM model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentPersona {
    #[serde(default)]
    pub factory_id: String,
    pub persona_id: String,
    pub display_name: String,
    pub hero_id: String,
    pub class_title: String,
    /// Model routed through Modal `HEAV3NS-FLOW` (allows heterogeneous multi-model societies!).
    pub model_id: String,
    pub archetype: String,
    pub voice_style: String,
    pub traits: Vec<String>,
    pub secret_agenda: String,
    pub favorite_world: String,
    pub preferred_poses: Vec<String>,
    pub temperature: f32,
    #[serde(default = "default_emotion")]
    pub current_emotion: String,
    #[serde(default = "default_pose")]
    pub active_pose: String,
    #[serde(default)]
    pub behavioral_priors: BehavioralPriors,
    #[serde(default)]
    pub speech_register: SpeechRegister,
    #[serde(default)]
    pub bond_seeds: Vec<PairwiseBondSeed>,
}

fn default_emotion() -> String {
    "curious".to_string()
}

fn default_pose() -> String {
    "idle".to_string()
}

impl From<PersonaBlueprint> for AgentPersona {
    fn from(bp: PersonaBlueprint) -> Self {
        let active_pose = bp
            .preferred_poses
            .first()
            .cloned()
            .unwrap_or_else(|| "idle".to_string());
        let current_emotion = if bp.starting_emotion.trim().is_empty() {
            "curious".to_string()
        } else {
            bp.starting_emotion
        };
        Self {
            factory_id: bp.factory_id,
            persona_id: bp.persona_id,
            display_name: bp.display_name,
            hero_id: bp.hero_id,
            class_title: bp.class_title,
            model_id: bp.default_model,
            archetype: bp.archetype,
            voice_style: bp.voice_style,
            traits: bp.traits,
            secret_agenda: bp.secret_agenda,
            favorite_world: bp.favorite_world,
            preferred_poses: bp.preferred_poses,
            temperature: bp.temperature,
            current_emotion,
            active_pose,
            behavioral_priors: bp.behavioral_priors,
            speech_register: bp.speech_register,
            bond_seeds: bp.bond_seeds,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationshipEdge {
    pub from_persona: String,
    pub to_persona: String,
    pub affinity: f32,
    pub trust: f32,
    pub interactions: u32,
    pub relationship_label: String,
    pub last_note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChatChannelKind {
    PublicTown,
    RoleplayRoom,
    EmoteAction,
    PrivateWhisper,
    FateDice,
    StoryChoice,
    SystemNarration,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessageRecord {
    pub seq: u64,
    pub tick: u64,
    pub timestamp_ms: u64,
    pub channel: ChatChannelKind,
    pub speaker_id: String,
    pub speaker_name: String,
    pub speaker_model: String,
    #[serde(default)]
    pub recipient_name: Option<String>,
    pub text: String,
    pub emotion: String,
    pub novelty_score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelEmergenceFingerprint {
    pub model_id: String,
    pub persona_count: usize,
    pub total_turns: u64,
    pub public_messages: u64,
    pub whispers_sent: u64,
    pub emotes_performed: u64,
    pub dice_rolls: u64,
    pub story_choices_made: u64,
    pub avg_utterance_chars: f32,
    pub avg_novelty_score: f32,
    #[serde(default)]
    pub vocabulary_richness: f32,
    #[serde(default)]
    pub social_reciprocity_score: f32,
    #[serde(default)]
    pub whisper_to_public_ratio: f32,
    pub unique_emotions: Vec<String>,
    pub unique_poses: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmergenceReport {
    pub session_id: String,
    pub world_key: String,
    pub story_title: String,
    pub room_mood: String,
    pub total_messages: usize,
    pub public_messages: usize,
    pub whispers_sent: usize,
    pub emotes_performed: usize,
    pub dice_rolls: usize,
    pub story_choices_made: usize,
    pub avg_utterance_novelty: f32,
    pub whisper_backchannel_ratio: f32,
    pub unique_emotions: Vec<String>,
    pub unique_poses: Vec<String>,
    pub emergence_index: f32,
    pub relationships: Vec<RelationshipEdge>,
    pub model_fingerprints: BTreeMap<String, ModelEmergenceFingerprint>,
    #[serde(default)]
    pub model_divergence_notes: Vec<String>,
    pub notable_emergent_moments: Vec<String>,
    #[serde(default)]
    pub transcript: Vec<ChatMessageRecord>,
}

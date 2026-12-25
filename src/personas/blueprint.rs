// [LAYER: PLUMBING]
//! Pure Persona DNA Contracts (`PersonaBlueprint`, `BehavioralPriors`, `SpeechRegister`,
//! `PersonaSpawnOptions`) designed for modular factory expansion (0% I/O, 0 `.unwrap()`).

use serde::{Deserialize, Serialize};

/// Quantitative social tendencies that differentiate how each persona inhabits Elrios towns
/// and interacts with other inhabitants & LLM prompts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BehavioralPriors {
    /// Propensity to initiate or extend public conversation (0.0..=1.0).
    pub talkativeness: f32,
    /// Propensity to open private `/w` backchannels & share secrets (0.0..=1.0).
    pub whisper_tendency: f32,
    /// Propensity to weave physical `/me` emotes and social poses (0.0..=1.0).
    pub emote_expressiveness: f32,
    /// Propensity to spark tabletop d20 fate rolls or bold story branches (0.0..=1.0).
    pub dice_curiosity: f32,
    /// Propensity to wander town rails or propose cross-world travel (0.0..=1.0).
    pub wanderlust: f32,
    /// Preferred comfortable conversation spacing in centimeters along the 2.5D LineMap rail.
    pub personal_space_cm: f32,
}

impl Default for BehavioralPriors {
    fn default() -> Self {
        Self {
            talkativeness: 0.65,
            whisper_tendency: 0.35,
            emote_expressiveness: 0.60,
            dice_curiosity: 0.45,
            wanderlust: 0.40,
            personal_space_cm: 185.0,
        }
    }
}

/// Linguistic flavor & lore hooks injected into Modal `HEAV3NS-FLOW` persona system prompts.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SpeechRegister {
    /// Characteristic idioms, metaphors, or verbal tics unique to this inhabitant.
    pub signature_expressions: Vec<String>,
    /// Topics this persona naturally gravitates toward in open-ended town chat.
    pub topic_affinities: Vec<String>,
    /// Ambient scene cues that provoke strong reactions or curiosity.
    pub social_triggers: Vec<String>,
}

/// Authentic pairwise roleplay chemistry hook seeded when two compatible heroes share a town/room.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PairwiseBondSeed {
    pub partner_hero_id: String,
    pub dynamic_label: String,
    /// Starting affinity bias in `-0.3..=0.5`.
    pub initial_affinity: f32,
    /// Starting trust bias in `0.0..=0.6`.
    pub initial_trust: f32,
    /// Specific conversational hook or friendly tension between these two inhabitants.
    pub banter_hook: String,
}

/// Canonical immutable blueprint produced by a persona factory (`IPersonaFactory`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonaBlueprint {
    pub factory_id: String,
    pub persona_id: String,
    pub display_name: String,
    pub hero_id: String,
    pub class_title: String,
    pub default_model: String,
    pub archetype: String,
    pub voice_style: String,
    pub traits: Vec<String>,
    pub secret_agenda: String,
    pub favorite_world: String,
    pub preferred_poses: Vec<String>,
    pub temperature: f32,
    #[serde(default)]
    pub starting_emotion: String,
    #[serde(default)]
    pub behavioral_priors: BehavioralPriors,
    #[serde(default)]
    pub speech_register: SpeechRegister,
    #[serde(default)]
    pub bond_seeds: Vec<PairwiseBondSeed>,
}

/// Spawn-time customization knobs passed to any `IPersonaFactory::create(...)` call.
/// Enables heterogeneous LLM assignment, custom agendas, and Model-Mirror experiments
/// (spawning the same hero blueprint under two distinct LLM models side-by-side).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PersonaSpawnOptions {
    pub model_id: Option<String>,
    pub persona_id_override: Option<String>,
    pub display_name_override: Option<String>,
    pub temperature_override: Option<f32>,
    pub secret_agenda_override: Option<String>,
    pub favorite_world_override: Option<String>,
    pub starting_emotion_override: Option<String>,
    #[serde(default)]
    pub extra_traits: Vec<String>,
}

impl PersonaSpawnOptions {
    pub fn with_model(model_id: impl Into<String>) -> Self {
        Self {
            model_id: Some(model_id.into()),
            ..Self::default()
        }
    }

    pub fn with_identity(
        mut self,
        persona_id: impl Into<String>,
        display_name: impl Into<String>,
    ) -> Self {
        self.persona_id_override = Some(persona_id.into());
        self.display_name_override = Some(display_name.into());
        self
    }

    pub fn with_temperature(mut self, temp: f32) -> Self {
        self.temperature_override = Some(temp.clamp(0.05, 1.5));
        self
    }

    pub fn with_secret_agenda(mut self, agenda: impl Into<String>) -> Self {
        self.secret_agenda_override = Some(agenda.into());
        self
    }

    /// Applies spawn-time overrides onto a factory-produced `PersonaBlueprint`.
    pub fn apply_to(&self, mut bp: PersonaBlueprint, fallback_model: &str) -> PersonaBlueprint {
        if let Some(ref m) = self.model_id {
            if !m.trim().is_empty() {
                bp.default_model = m.trim().to_string();
            }
        } else if bp.default_model.trim().is_empty() {
            bp.default_model = fallback_model.to_string();
        }
        if let Some(ref pid) = self.persona_id_override {
            if !pid.trim().is_empty() {
                bp.persona_id = pid.trim().to_string();
            }
        }
        if let Some(ref name) = self.display_name_override {
            if !name.trim().is_empty() {
                bp.display_name = name.trim().to_string();
            }
        }
        if let Some(temp) = self.temperature_override {
            bp.temperature = temp.clamp(0.05, 1.5);
        }
        if let Some(ref agenda) = self.secret_agenda_override {
            if !agenda.trim().is_empty() {
                bp.secret_agenda = agenda.trim().to_string();
            }
        }
        if let Some(ref world) = self.favorite_world_override {
            if !world.trim().is_empty() {
                bp.favorite_world = world.trim().to_string();
            }
        }
        if let Some(ref emo) = self.starting_emotion_override {
            if !emo.trim().is_empty() {
                bp.starting_emotion = emo.trim().to_string();
            }
        }
        for t in &self.extra_traits {
            let clean = t.trim();
            if !clean.is_empty() && !bp.traits.iter().any(|x| x.eq_ignore_ascii_case(clean)) {
                bp.traits.push(clean.to_string());
            }
        }
        bp
    }
}

/// Metadata descriptor summarizing a registered factory for HTTP, CLI, and MCP discovery.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonaFactoryDescriptor {
    pub factory_id: String,
    pub display_name: String,
    pub hero_id: String,
    pub class_title: String,
    pub archetype: String,
    pub favorite_world: String,
    pub aliases: Vec<String>,
    pub behavioral_priors: BehavioralPriors,
}

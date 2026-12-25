// [LAYER: PLUMBING]
//! Extensible Persona Factory Patterns (0% I/O, 0 `.unwrap()`):
//!   - `IPersonaFactory`: Factory Method trait implemented by each modular inhabitant factory
//!   - `PersonaBuilder`: Fluent Builder for crafting custom OCs, wandering NPCs, or experimental variants
//!   - `PersonaFactoryRegistry`: Abstract Factory & dynamic registry for built-in + custom persona factories
//!   - `CohortFactory`: Curated emergent multi-model society presets (incl. Model-Mirror experiments)

use crate::personas::blueprint::{
    BehavioralPriors, PairwiseBondSeed, PersonaBlueprint, PersonaFactoryDescriptor,
    PersonaSpawnOptions, SpeechRegister,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Factory Method trait for modular inhabitants.
/// Implement this trait in a new file under `src/personas/` and register it with
/// `PersonaFactoryRegistry::register(...)` to expand the living world cast cleanly.
pub trait IPersonaFactory: Send + Sync {
    /// Canonical lowercase factory identifier (e.g. `"aisha"`, `"eve"`, `"wandering_bard"`).
    fn factory_id(&self) -> &str;

    /// Lookup aliases (hero ID, persona ID, nickname, or class keywords).
    fn aliases(&self) -> Vec<String>;

    /// Constructs a base `PersonaBlueprint` before spawn-time overrides are applied.
    fn build_base(&self, default_model: &str) -> PersonaBlueprint;

    /// Creates a configured `PersonaBlueprint` with optional spawn-time overrides.
    fn create(&self, default_model: &str, options: &PersonaSpawnOptions) -> PersonaBlueprint {
        let base = self.build_base(default_model);
        options.apply_to(base, default_model)
    }

    /// Returns a lightweight catalog descriptor for CLI/HTTP/MCP inspection.
    fn descriptor(&self, default_model: &str) -> PersonaFactoryDescriptor {
        let sample = self.build_base(default_model);
        PersonaFactoryDescriptor {
            factory_id: self.factory_id().to_string(),
            display_name: sample.display_name,
            hero_id: sample.hero_id,
            class_title: sample.class_title,
            archetype: sample.archetype,
            favorite_world: sample.favorite_world,
            aliases: self.aliases(),
            behavioral_priors: sample.behavioral_priors,
        }
    }
}

/// Fluent Builder for authoring custom original inhabitants (OCs, town keepers, experiment personas)
/// or turning a blueprint into a reusable `CustomBlueprintFactory`.
#[derive(Debug, Clone)]
pub struct PersonaBuilder {
    blueprint: PersonaBlueprint,
    aliases: Vec<String>,
}

impl PersonaBuilder {
    pub fn new(
        factory_id: impl Into<String>,
        display_name: impl Into<String>,
        hero_id: impl Into<String>,
    ) -> Self {
        let fid = factory_id.into().trim().to_ascii_lowercase();
        let name = display_name.into();
        let hero = hero_id.into().trim().to_ascii_lowercase();
        let persona_id = format!("persona_{fid}");
        let aliases = vec![fid.clone(), persona_id.clone(), name.to_ascii_lowercase()];
        Self {
            blueprint: PersonaBlueprint {
                factory_id: fid,
                persona_id,
                display_name: name,
                hero_id: hero,
                class_title: "Elrios Traveler".to_string(),
                default_model: String::new(),
                archetype: "Curious Wanderer".to_string(),
                voice_style: "warm, observant, conversational".to_string(),
                traits: vec!["curious".into(), "expressive".into()],
                secret_agenda: "Collecting untold lantern-lit stories across Elrios.".to_string(),
                favorite_world: "ruben_village".to_string(),
                preferred_poses: vec!["wave".into(), "sit_emote".into(), "idle".into()],
                temperature: 0.78,
                starting_emotion: "curious".to_string(),
                behavioral_priors: BehavioralPriors::default(),
                speech_register: SpeechRegister::default(),
                bond_seeds: Vec::new(),
            },
            aliases,
        }
    }

    pub fn persona_id(mut self, id: impl Into<String>) -> Self {
        self.blueprint.persona_id = id.into();
        self
    }

    pub fn class_title(mut self, title: impl Into<String>) -> Self {
        self.blueprint.class_title = title.into();
        self
    }

    pub fn default_model(mut self, model: impl Into<String>) -> Self {
        self.blueprint.default_model = model.into();
        self
    }

    pub fn archetype(mut self, archetype: impl Into<String>) -> Self {
        self.blueprint.archetype = archetype.into();
        self
    }

    pub fn voice_style(mut self, style: impl Into<String>) -> Self {
        self.blueprint.voice_style = style.into();
        self
    }

    pub fn traits(mut self, traits: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.blueprint.traits = traits.into_iter().map(Into::into).collect();
        self
    }

    pub fn secret_agenda(mut self, agenda: impl Into<String>) -> Self {
        self.blueprint.secret_agenda = agenda.into();
        self
    }

    pub fn favorite_world(mut self, world: impl Into<String>) -> Self {
        self.blueprint.favorite_world = world.into();
        self
    }

    pub fn preferred_poses(mut self, poses: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.blueprint.preferred_poses = poses.into_iter().map(Into::into).collect();
        self
    }

    pub fn temperature(mut self, temp: f32) -> Self {
        self.blueprint.temperature = temp.clamp(0.05, 1.5);
        self
    }

    pub fn starting_emotion(mut self, emotion: impl Into<String>) -> Self {
        self.blueprint.starting_emotion = emotion.into();
        self
    }

    pub fn behavioral_priors(mut self, priors: BehavioralPriors) -> Self {
        self.blueprint.behavioral_priors = priors;
        self
    }

    pub fn speech_register(mut self, register: SpeechRegister) -> Self {
        self.blueprint.speech_register = register;
        self
    }

    pub fn add_bond_seed(mut self, seed: PairwiseBondSeed) -> Self {
        self.blueprint.bond_seeds.push(seed);
        self
    }

    pub fn add_alias(mut self, alias: impl Into<String>) -> Self {
        let a = alias.into().trim().to_ascii_lowercase();
        if !a.is_empty() && !self.aliases.contains(&a) {
            self.aliases.push(a);
        }
        self
    }

    pub fn build_blueprint(self) -> PersonaBlueprint {
        self.blueprint
    }

    pub fn build_factory(self) -> CustomBlueprintFactory {
        CustomBlueprintFactory {
            blueprint: self.blueprint,
            aliases: self.aliases,
        }
    }
}

/// Reusable runtime factory backed by a `PersonaBlueprint` (created via `PersonaBuilder` or JSON).
#[derive(Debug, Clone)]
pub struct CustomBlueprintFactory {
    blueprint: PersonaBlueprint,
    aliases: Vec<String>,
}

impl IPersonaFactory for CustomBlueprintFactory {
    fn factory_id(&self) -> &str {
        &self.blueprint.factory_id
    }

    fn aliases(&self) -> Vec<String> {
        self.aliases.clone()
    }

    fn build_base(&self, default_model: &str) -> PersonaBlueprint {
        let mut bp = self.blueprint.clone();
        if bp.default_model.trim().is_empty() {
            bp.default_model = default_model.to_string();
        }
        bp
    }
}

/// Abstract Factory & Dynamic Registry holding all built-in hero factories plus any custom
/// inhabitant factories registered at runtime.
pub struct PersonaFactoryRegistry {
    ordered_ids: Vec<String>,
    factories: BTreeMap<String, Box<dyn IPersonaFactory>>,
}

impl PersonaFactoryRegistry {
    pub fn empty() -> Self {
        Self {
            ordered_ids: Vec::new(),
            factories: BTreeMap::new(),
        }
    }

    /// Registers (or replaces) a persona factory dynamically.
    pub fn register(&mut self, factory: Box<dyn IPersonaFactory>) {
        let id = factory.factory_id().trim().to_ascii_lowercase();
        if !self.factories.contains_key(&id) {
            self.ordered_ids.push(id.clone());
        }
        self.factories.insert(id, factory);
    }

    pub fn len(&self) -> usize {
        self.factories.len()
    }

    pub fn is_empty(&self) -> bool {
        self.factories.is_empty()
    }

    pub fn factory_ids(&self) -> Vec<String> {
        self.ordered_ids.clone()
    }

    /// Finds a registered factory by `factory_id`, alias, display name, or class title substring.
    pub fn resolve_factory(&self, query: &str) -> Option<&dyn IPersonaFactory> {
        let q = query.trim().to_ascii_lowercase();
        if let Some(f) = self.factories.get(&q) {
            return Some(f.as_ref());
        }
        for id in &self.ordered_ids {
            if let Some(f) = self.factories.get(id) {
                if f.aliases().iter().any(|a| a.eq_ignore_ascii_case(&q)) {
                    return Some(f.as_ref());
                }
            }
        }
        for id in &self.ordered_ids {
            if let Some(f) = self.factories.get(id) {
                let sample = f.build_base("");
                if sample.display_name.to_ascii_lowercase() == q
                    || sample.class_title.to_ascii_lowercase().contains(&q)
                {
                    return Some(f.as_ref());
                }
            }
        }
        None
    }

    /// Creates a `PersonaBlueprint` for `query` with optional spawn overrides, falling back to the
    /// first registered factory when unknown.
    pub fn create(
        &self,
        query: &str,
        default_model: &str,
        options: &PersonaSpawnOptions,
    ) -> Option<PersonaBlueprint> {
        let factory = self
            .resolve_factory(query)
            .or_else(|| self.ordered_ids.first().and_then(|id| self.factories.get(id).map(Box::as_ref)))?;
        Some(factory.create(default_model, options))
    }

    /// Instantiates one `PersonaBlueprint` per registered factory in deterministic registration order.
    pub fn build_full_cast(&self, default_model: &str) -> Vec<PersonaBlueprint> {
        let opts = PersonaSpawnOptions::default();
        self.ordered_ids
            .iter()
            .filter_map(|id| self.factories.get(id).map(|f| f.create(default_model, &opts)))
            .collect()
    }

    /// Lists lightweight descriptors for every registered persona factory.
    pub fn list_descriptors(&self, default_model: &str) -> Vec<PersonaFactoryDescriptor> {
        self.ordered_ids
            .iter()
            .filter_map(|id| self.factories.get(id).map(|f| f.descriptor(default_model)))
            .collect()
    }
}

/// Curated emergent society cohort specification created by `CohortFactory`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CohortPresetDescriptor {
    pub preset_id: String,
    pub title: String,
    pub description: String,
    pub recommended_story: String,
    pub member_count: usize,
}

/// High-level Abstract Factory for assembling interesting multi-persona & multi-model societies
/// to observe emergent dynamics (mixed-model salons, Model-Mirror duels, full festivals).
pub struct CohortFactory;

impl CohortFactory {
    pub fn list_presets() -> Vec<CohortPresetDescriptor> {
        vec![
            CohortPresetDescriptor {
                preset_id: "velder_mystery_salon".to_string(),
                title: "Velder Mystery Salon".to_string(),
                description: "Aisha, Raven, Eve, and Elesis across heterogeneous LLMs investigating twilight secrets.".to_string(),
                recommended_story: "tpl_velder_shadows".to_string(),
                member_count: 4,
            },
            CohortPresetDescriptor {
                preset_id: "hearthfire_storytellers".to_string(),
                title: "Hearthfire Storytellers".to_string(),
                description: "Rena, Chung, Ara, and Elsword trading Elrios folklore, tea recipes, and lantern wishes.".to_string(),
                recommended_story: "tpl_courtyard_tea".to_string(),
                member_count: 4,
            },
            CohortPresetDescriptor {
                preset_id: "model_mirror_experiment".to_string(),
                title: "Model-Mirror Emergence Experiment".to_string(),
                description: "Identical Aisha & Raven persona DNA instantiated across two distinct LLMs to isolate model-driven emergence.".to_string(),
                recommended_story: "tpl_hamel_fountain".to_string(),
                member_count: 4,
            },
            CohortPresetDescriptor {
                preset_id: "all_eight_festival".to_string(),
                title: "All-8 Elrios Lantern Festival".to_string(),
                description: "All 8 canonical HEAV3NS-CLIENT heroes inhabiting the same village across multiple models.".to_string(),
                recommended_story: "tpl_ruben_festival".to_string(),
                member_count: 8,
            },
        ]
    }

    /// Instantiates a named society cohort from the given `PersonaFactoryRegistry`.
    pub fn build_cohort(
        registry: &PersonaFactoryRegistry,
        preset_id: &str,
        primary_model: &str,
        contrast_models: &[String],
    ) -> Vec<PersonaBlueprint> {
        let model_at = |idx: usize| -> String {
            if idx == 0 || contrast_models.is_empty() {
                primary_model.to_string()
            } else {
                contrast_models[(idx - 1) % contrast_models.len()].clone()
            }
        };

        match preset_id.trim().to_ascii_lowercase().as_str() {
            "hearthfire_storytellers" => ["rena", "chung", "ara", "elsword"]
                .iter()
                .enumerate()
                .filter_map(|(i, h)| {
                    registry.create(h, primary_model, &PersonaSpawnOptions::with_model(model_at(i)))
                })
                .collect(),
            "model_mirror_experiment" => {
                let contrast = contrast_models
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "claude-sonnet-4".to_string());
                let specs = [
                    (
                        "aisha",
                        PersonaSpawnOptions::with_model(primary_model)
                            .with_identity("persona_aisha_primary", "Aisha (Glimmer)"),
                    ),
                    (
                        "aisha",
                        PersonaSpawnOptions::with_model(contrast.clone())
                            .with_identity("persona_aisha_mirror", "Aisha (Mirror)"),
                    ),
                    (
                        "raven",
                        PersonaSpawnOptions::with_model(primary_model)
                            .with_identity("persona_raven_primary", "Raven (Glimmer)"),
                    ),
                    (
                        "raven",
                        PersonaSpawnOptions::with_model(contrast)
                            .with_identity("persona_raven_mirror", "Raven (Mirror)"),
                    ),
                ];
                specs
                    .iter()
                    .filter_map(|(h, opts)| registry.create(h, primary_model, opts))
                    .collect()
            }
            "all_eight_festival" => registry
                .factory_ids()
                .iter()
                .enumerate()
                .filter_map(|(i, fid)| {
                    registry.create(
                        fid,
                        primary_model,
                        &PersonaSpawnOptions::with_model(model_at(i)),
                    )
                })
                .collect(),
            _ => ["aisha", "raven", "eve", "elesis"]
                .iter()
                .enumerate()
                .filter_map(|(i, h)| {
                    registry.create(h, primary_model, &PersonaSpawnOptions::with_model(model_at(i)))
                })
                .collect(),
        }
    }
}

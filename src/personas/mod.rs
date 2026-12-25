// [LAYER: PLUMBING]
//! Dedicated, Expandable Persona Factory Architecture for `HEAV3NS-PLAYER` (0% I/O, 0 `.unwrap()`).
//!
//! Layout:
//!   - `blueprint.rs`: Pure Persona DNA (`PersonaBlueprint`, `BehavioralPriors`, `SpeechRegister`, `PersonaSpawnOptions`)
//!   - `factory.rs`: `IPersonaFactory` trait, `PersonaBuilder`, `PersonaFactoryRegistry`, `CohortFactory`
//!   - `heroes/`: One modular factory file per `HEAV3NS-CLIENT` hero (add new files here to expand the cast!)

pub mod blueprint;
pub mod factory;
pub mod heroes;

use crate::personas::blueprint::{PersonaBlueprint, PersonaSpawnOptions};
use crate::personas::factory::{IPersonaFactory, PersonaFactoryRegistry};
use crate::personas::heroes::register_builtin_hero_factories;

impl Default for PersonaFactoryRegistry {
    fn default() -> Self {
        Self::with_builtin_heroes()
    }
}

impl PersonaFactoryRegistry {
    /// Creates a registry pre-populated with all 8 canonical `HEAV3NS-CLIENT` hero factories.
    pub fn with_builtin_heroes() -> Self {
        let mut reg = Self::empty();
        register_builtin_hero_factories(&mut reg);
        reg
    }
}

/// Convenience helper returning all 8 built-in `HEAV3NS-CLIENT` hero blueprints via `PersonaFactoryRegistry`.
pub fn builtin_persona_cast(default_model: &str) -> Vec<PersonaBlueprint> {
    PersonaFactoryRegistry::with_builtin_heroes().build_full_cast(default_model)
}

/// Convenience helper resolving a single hero/persona blueprint by ID, alias, display name, or class title.
pub fn create_persona_blueprint(
    query: &str,
    default_model: &str,
    options: &PersonaSpawnOptions,
) -> PersonaBlueprint {
    let reg = PersonaFactoryRegistry::with_builtin_heroes();
    reg.create(query, default_model, options)
        .unwrap_or_else(|| heroes::elsword::ElswordPersonaFactory.build_base(default_model))
}

// [LAYER: PLUMBING]
//! Modular Hero Persona Factory Registry (`src/personas/heroes/`).
//! Add a new hero or inhabitant module here and register it in `register_builtin_hero_factories`.

pub mod aisha;
pub mod ara;
pub mod chung;
pub mod elesis;
pub mod elsword;
pub mod eve;
pub mod raven;
pub mod rena;

use crate::personas::factory::PersonaFactoryRegistry;

/// Registers all 8 canonical `HEAV3NS-CLIENT` hero persona factories in deterministic order.
pub fn register_builtin_hero_factories(registry: &mut PersonaFactoryRegistry) {
    registry.register(Box::new(elsword::ElswordPersonaFactory));
    registry.register(Box::new(aisha::AishaPersonaFactory));
    registry.register(Box::new(rena::RenaPersonaFactory));
    registry.register(Box::new(raven::RavenPersonaFactory));
    registry.register(Box::new(eve::EvePersonaFactory));
    registry.register(Box::new(chung::ChungPersonaFactory));
    registry.register(Box::new(ara::AraPersonaFactory));
    registry.register(Box::new(elesis::ElesisPersonaFactory));
}

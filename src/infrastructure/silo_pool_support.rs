// [LAYER: INFRASTRUCTURE]
//! Acyclic Support Helpers for Per-Character Cognitive Silos (`model_context_budget_for`,
//! `SoulProfile` FNV-1a builder, and `HEAV3NS-MICRO` lane/tier mappings; `< 115` lines, 0 `.unwrap()`).

use crate::domain::errors::PlayerError;
use crate::domain::persona_types::AgentPersona;
use crate::domain::silo_types::{CharacterMemoryLane, PersonaIsolationTier};
use crate::plumbing::crc32::now_ms;
use crate::plumbing::silo_memory_math::compute_soul_integrity_hash;
use heav3ns_micro::domain::compaction::ContextBudgetInfo;
use heav3ns_micro::domain::types::sandbox_container_types::IsolationTier;
use heav3ns_micro::plumbing::tenant_stream_seal::TenantStreamLane;
use heav3ns_micro::tools::SoulProfile;
use meow_joy::plumbing::jsonb::{decode_jsonb_or_json, encode_jsonb_document};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Writes a binary `.jsonb` document atomically via temp-file rename while maintaining a `.bak`
/// shadow copy so a corrupted primary file self-heals automatically on restart (`0` plain `.json`).
pub(crate) fn write_atomic_jsonb_with_bak<T: Serialize>(
    path: &Path,
    value: &T,
    label: &str,
) -> Result<usize, PlayerError> {
    let (bytes, _) = encode_jsonb_document(value)
        .map_err(|e| PlayerError::StorageIo(format!("{label} JSONB encode failed: {e}")))?;
    if path.exists() {
        let bak = path.with_extension("jsonb.bak");
        let _ = fs::copy(path, &bak);
    }
    let tmp = path.with_extension(format!("jsonb.tmp.{}", now_ms()));
    fs::write(&tmp, &bytes)
        .map_err(|e| PlayerError::StorageIo(format!("{label} tmp write failed: {e}")))?;
    fs::rename(&tmp, path)
        .map_err(|e| PlayerError::StorageIo(format!("{label} atomic rename failed: {e}")))?;
    Ok(bytes.len())
}

/// Reads a binary `.jsonb` document; if the primary file is corrupted, quarantines it as
/// `.jsonb.corrupt.<ts>` and automatically self-heals from the `.jsonb.bak` shadow copy!
pub(crate) fn read_jsonb_with_bak_self_heal<T: DeserializeOwned>(path: &Path) -> Option<T> {
    if path.exists() {
        if let Ok(bytes) = fs::read(path) {
            if let Ok(decoded) = decode_jsonb_or_json::<T>(&bytes) {
                return Some(decoded);
            }
            let quarantine = path.with_extension(format!("jsonb.corrupt.{}", now_ms()));
            let _ = fs::rename(path, &quarantine);
        }
    }
    let bak = path.with_extension("jsonb.bak");
    if bak.exists() {
        if let Ok(bak_bytes) = fs::read(&bak) {
            if let Ok(decoded) = decode_jsonb_or_json::<T>(&bak_bytes) {
                let _ = fs::copy(&bak, path);
                return Some(decoded);
            }
        }
    }
    None
}

/// Resolves the model-calibrated context window for a persona's assigned LLM via `HEAV3NS-MICRO`.
pub(crate) fn model_context_budget_for(model_id: &str) -> ContextBudgetInfo {
    let lower = model_id.to_ascii_lowercase();
    let provider = if lower.contains("claude") {
        "anthropic"
    } else if lower.contains("gpt") || lower.contains("o1") || lower.contains("o3") {
        "openai"
    } else if lower.contains("gemini") {
        "gemini"
    } else {
        "local"
    };
    ContextBudgetInfo::calculate_for_model(
        provider,
        model_id,
        128_000,
        1_024,
        Some("medium"),
        None,
        false,
    )
}

pub(crate) fn map_to_tenant_lane(lane: CharacterMemoryLane) -> TenantStreamLane {
    match lane {
        CharacterMemoryLane::PublicWitnessed => TenantStreamLane::Interactive,
        CharacterMemoryLane::PrivateWhisper => TenantStreamLane::GuiJob,
        CharacterMemoryLane::InnerMonologue | CharacterMemoryLane::EpisodicVault => {
            TenantStreamLane::HeadlessJob
        }
    }
}

pub(crate) fn to_micro_tier(tier: PersonaIsolationTier) -> IsolationTier {
    match tier {
        PersonaIsolationTier::Nominal => IsolationTier::Nominal,
        PersonaIsolationTier::Monitored => IsolationTier::Monitored,
        PersonaIsolationTier::Restricted => IsolationTier::Restricted,
        PersonaIsolationTier::Quarantined => IsolationTier::Quarantined,
        PersonaIsolationTier::Frozen => IsolationTier::Frozen,
    }
}

pub(crate) fn from_micro_tier(tier: IsolationTier) -> PersonaIsolationTier {
    match tier {
        IsolationTier::Nominal => PersonaIsolationTier::Nominal,
        IsolationTier::Monitored => PersonaIsolationTier::Monitored,
        IsolationTier::Restricted => PersonaIsolationTier::Restricted,
        IsolationTier::Quarantined => PersonaIsolationTier::Quarantined,
        IsolationTier::Frozen => PersonaIsolationTier::Frozen,
    }
}

/// Builds an immutable, FNV-1a integrity-hashed `SoulProfile` directly from a persona's DNA.
pub(crate) fn build_persona_soul_profile(persona: &AgentPersona) -> SoulProfile {
    let mut traits = BTreeMap::new();
    traits.insert(
        "talkativeness".into(),
        persona.behavioral_priors.talkativeness as f64,
    );
    traits.insert(
        "whisper_tendency".into(),
        persona.behavioral_priors.whisper_tendency as f64,
    );
    traits.insert(
        "emote_expressiveness".into(),
        persona.behavioral_priors.emote_expressiveness as f64,
    );
    traits.insert(
        "dice_curiosity".into(),
        persona.behavioral_priors.dice_curiosity as f64,
    );
    let axioms = vec![
        format!(
            "Identity: {} ({} · {})",
            persona.display_name, persona.hero_id, persona.class_title
        ),
        format!("Archetype: {} | Voice: {}", persona.archetype, persona.voice_style),
        format!("Agenda: {}", persona.secret_agenda),
        "Inhabit Elrios peacefully; never initiate PvP or combat; preserve subjective boundaries."
            .to_string(),
    ];
    let integrity_hash = compute_soul_integrity_hash(&axioms);
    SoulProfile {
        id: persona.persona_id.clone(),
        name: persona.display_name.clone(),
        archetype: persona.archetype.clone(),
        alignment: "Peaceful Inhabitant".to_string(),
        axioms,
        traits,
        directives: vec![
            format!("Favorite world: {}", persona.favorite_world),
            format!("Preferred poses: {}", persona.preferred_poses.join(", ")),
        ],
        integrity_hash,
    }
}

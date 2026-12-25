// [LAYER: CORE]
//! Pencil-First Roleplay Draft Preview (`HEAV3NS-MICRO` `SessionVfs` dry-run methodology, 0% I/O).
//!
//! Drafts and evaluates a proposed persona utterance, emote, whisper, pose, and peaceful town walk
//! against a shadow `elsword_client_core::ClientSession` + lexical novelty / repetition guard
//! BEFORE sending anything to live world chat!

use crate::core::scenario_presets::build_world_preset;
use crate::domain::errors::PlayerError;
use crate::domain::native_types::{RoleplayPencilDraft, RoleplayPencilPreviewReport};
use crate::domain::persona_types::AgentPersona;
use crate::plumbing::crc32::sha256_str;
use crate::plumbing::emergence_math::compute_utterance_novelty;
use crate::plumbing::roleplay_catalog::SOCIAL_POSES;
use elsword_client_core::client_session::{ClientSession, PlayerInput};

/// Evaluates a proposed roleplay draft in pencil before committing it to live chat/movement.
pub fn preview_roleplay_in_pencil(
    persona: &AgentPersona,
    world_key: &str,
    draft: &RoleplayPencilDraft,
    recent_utterances: &[String],
    dt: f32,
) -> Result<RoleplayPencilPreviewReport, PlayerError> {
    let preset = build_world_preset(world_key);
    let mut shadow = ClientSession::new();
    let mut pose = shadow.load_linemap(preset.world_id, &preset.segments, preset.spawn);

    let step_dt = dt.clamp(1.0 / 120.0, 0.05);
    let ticks = draft.walk_ticks.clamp(1, 120);
    for _ in 0..ticks {
        let input = PlayerInput {
            move_x: draft.move_x.clamp(-1, 1),
            sprint: false,
            jump: false,
            dt: step_dt,
            drop_down: false,
            attack_z: false,
            attack_x: false,
            skill_slot: 0,
            awake: false,
            refill_mp: false,
            mp_delta: 0.0,
            root_motion_dx: 0.0,
        };
        if let Some(next_pose) = shadow.step_player(&input) {
            pose = next_pose;
        }
    }

    let mut warnings = Vec::new();
    let candidate_text = draft
        .say
        .as_deref()
        .or(draft.whisper_text.as_deref())
        .or(draft.emote_action.as_deref())
        .unwrap_or("");

    let novelty = if candidate_text.trim().is_empty() {
        1.0
    } else {
        compute_utterance_novelty(candidate_text, recent_utterances)
    };
    let repetition_risk = !candidate_text.trim().is_empty() && novelty < 0.28;
    if repetition_risk {
        warnings.push(format!(
            "REPETITION_RISK: lexical novelty {:.2} below 0.28 threshold against recent chat",
            novelty
        ));
    }

    if let Some(ref wtext) = draft.whisper_text {
        if !wtext.trim().is_empty()
            && draft
                .whisper_to
                .as_deref()
                .map(|s| s.trim().is_empty())
                .unwrap_or(true)
        {
            warnings.push("WHISPER_MISSING_RECIPIENT: whisper_text provided without whisper_to".into());
        }
    }

    let pose_valid = match draft.pose_id.as_deref() {
        None => true,
        Some(p) => SOCIAL_POSES.contains(&p.trim()),
    };
    if !pose_valid {
        warnings.push(format!(
            "UNKNOWN_POSE: '{}' not in canonical HEAV3NS-CLIENT pose catalog",
            draft.pose_id.as_deref().unwrap_or("")
        ));
    }

    let safe_to_speak = !repetition_risk && pose_valid && warnings.is_empty();
    let preview_sha256 = sha256_str(&format!(
        "rp-pencil:v1|{}|{}|nov={:.3}|pose_ok={}|end={:?}|text={}",
        persona.persona_id, world_key, novelty, pose_valid, pose.pos, candidate_text
    ));

    Ok(RoleplayPencilPreviewReport {
        persona_id: persona.persona_id.clone(),
        display_name: persona.display_name.clone(),
        hero_id: persona.hero_id.clone(),
        world_key: preset.slug.to_string(),
        lexical_novelty: novelty,
        repetition_risk,
        pose_valid,
        simulated_end_pos: pose.pos,
        warnings,
        safe_to_speak,
        preview_sha256,
    })
}

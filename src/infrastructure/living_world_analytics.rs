// [LAYER: INFRASTRUCTURE]
//! Pairwise Bond Seeding & Cross-Model Emergence Report Assembly (`LivingWorldSandboxEnv` companion,
//! `< 200` lines, Tier-1 clean, 0 `.unwrap()`).

use crate::domain::persona_types::{
    AgentPersona, ChatChannelKind, ChatMessageRecord, EmergenceReport, ModelEmergenceFingerprint,
    RelationshipEdge,
};
use crate::plumbing::emergence_math::{
    compute_emergence_index, compute_social_reciprocity, compute_vocabulary_richness,
    synthesize_model_divergence_notes,
};
use std::collections::{BTreeMap, BTreeSet};

/// Seeds directional `RelationshipEdge` entries whenever a newly spawned persona shares a
/// `PairwiseBondSeed` with any inhabitant already present in the room (and vice versa).
pub(crate) fn seed_pairwise_bonds_for_newcomer(
    newcomer: &AgentPersona,
    existing: &[&AgentPersona],
    relationships: &mut BTreeMap<String, RelationshipEdge>,
) {
    for other in existing {
        if newcomer
            .display_name
            .eq_ignore_ascii_case(&other.display_name)
        {
            continue;
        }
        if let Some(seed) = newcomer
            .bond_seeds
            .iter()
            .find(|b| b.partner_hero_id.eq_ignore_ascii_case(&other.hero_id))
        {
            let key = format!("{}->{}", newcomer.display_name, other.display_name);
            relationships.entry(key).or_insert_with(|| RelationshipEdge {
                from_persona: newcomer.display_name.clone(),
                to_persona: other.display_name.clone(),
                affinity: seed.initial_affinity.clamp(-1.0, 1.0),
                trust: seed.initial_trust.clamp(0.0, 1.0),
                interactions: 0,
                relationship_label: seed.dynamic_label.clone(),
                last_note: seed.banter_hook.chars().take(96).collect(),
            });
        }
        if let Some(seed) = other
            .bond_seeds
            .iter()
            .find(|b| b.partner_hero_id.eq_ignore_ascii_case(&newcomer.hero_id))
        {
            let key = format!("{}->{}", other.display_name, newcomer.display_name);
            relationships.entry(key).or_insert_with(|| RelationshipEdge {
                from_persona: other.display_name.clone(),
                to_persona: newcomer.display_name.clone(),
                affinity: seed.initial_affinity.clamp(-1.0, 1.0),
                trust: seed.initial_trust.clamp(0.0, 1.0),
                interactions: 0,
                relationship_label: seed.dynamic_label.clone(),
                last_note: seed.banter_hook.chars().take(96).collect(),
            });
        }
    }
}

/// Assembles a complete quantitative `EmergenceReport` including per-model vocabulary richness,
/// social reciprocity, whisper-to-public ratio, cross-model divergence notes, and readable transcript.
#[allow(clippy::too_many_arguments)]
pub(crate) fn assemble_emergence_report(
    session_id: &str,
    world_key: &str,
    story_title: &str,
    room_mood: &str,
    personas: &[&AgentPersona],
    chat_log: &[ChatMessageRecord],
    relationships: &BTreeMap<String, RelationshipEdge>,
    notable_moments: &[String],
) -> EmergenceReport {
    let mut public_messages = 0usize;
    let mut whispers_sent = 0usize;
    let mut emotes_performed = 0usize;
    let mut dice_rolls = 0usize;
    let mut story_choices_made = 0usize;
    let mut novelty_sum = 0.0f32;
    let mut unique_emotions = BTreeSet::new();
    let mut unique_poses = BTreeSet::new();

    #[derive(Default)]
    struct ModelAccum {
        personas: BTreeSet<String>,
        turns: u64,
        public_msgs: u64,
        whispers: u64,
        emotes: u64,
        dice: u64,
        choices: u64,
        char_sum: usize,
        novelty_sum: f32,
        emotions: BTreeSet<String>,
        poses: BTreeSet<String>,
        utterances: Vec<String>,
    }
    let mut by_model: BTreeMap<String, ModelAccum> = BTreeMap::new();
    let inhabitant_names: Vec<String> = personas.iter().map(|p| p.display_name.clone()).collect();

    for p in personas {
        unique_emotions.insert(p.current_emotion.clone());
        unique_poses.insert(p.active_pose.clone());
        let acc = by_model.entry(p.model_id.clone()).or_default();
        acc.personas.insert(p.persona_id.clone());
        acc.emotions.insert(p.current_emotion.clone());
        acc.poses.insert(p.active_pose.clone());
    }

    for msg in chat_log {
        novelty_sum += msg.novelty_score;
        unique_emotions.insert(msg.emotion.clone());
        let acc = by_model.entry(msg.speaker_model.clone()).or_default();
        acc.turns += 1;
        acc.char_sum += msg.text.len();
        acc.novelty_sum += msg.novelty_score;
        acc.emotions.insert(msg.emotion.clone());
        acc.utterances.push(msg.text.clone());

        match msg.channel {
            ChatChannelKind::PublicTown | ChatChannelKind::RoleplayRoom => {
                public_messages += 1;
                acc.public_msgs += 1;
            }
            ChatChannelKind::PrivateWhisper => {
                whispers_sent += 1;
                acc.whispers += 1;
            }
            ChatChannelKind::EmoteAction => {
                emotes_performed += 1;
                acc.emotes += 1;
            }
            ChatChannelKind::FateDice => {
                dice_rolls += 1;
                acc.dice += 1;
            }
            ChatChannelKind::StoryChoice => {
                story_choices_made += 1;
                acc.choices += 1;
            }
            ChatChannelKind::SystemNarration => {}
        }
    }

    let total_messages = chat_log.len();
    let avg_novelty = if total_messages > 0 {
        novelty_sum / (total_messages as f32)
    } else {
        0.0
    };
    let whisper_ratio = if total_messages > 0 {
        (whispers_sent as f32) / (total_messages as f32)
    } else {
        0.0
    };
    let emergence_index = compute_emergence_index(
        avg_novelty,
        whisper_ratio,
        unique_emotions.len(),
        unique_poses.len(),
        dice_rolls + story_choices_made,
    );

    let mut divergence_inputs: Vec<(String, f32, f32, f32, usize)> = Vec::new();
    let model_fingerprints: BTreeMap<String, ModelEmergenceFingerprint> = by_model
        .into_iter()
        .map(|(model_id, a)| {
            let denom = a.turns.max(1) as f32;
            let avg_nov = a.novelty_sum / denom;
            let vocab = compute_vocabulary_richness(&a.utterances);
            let reciprocity = compute_social_reciprocity(&a.utterances, &inhabitant_names);
            let w_to_p = (a.whispers as f32) / (a.public_msgs.max(1) as f32);
            let emo_cnt = a.emotions.len();
            if model_id != "human" && a.turns > 0 {
                divergence_inputs.push((model_id.clone(), avg_nov, vocab, w_to_p, emo_cnt));
            }
            (
                model_id.clone(),
                ModelEmergenceFingerprint {
                    model_id,
                    persona_count: a.personas.len(),
                    total_turns: a.turns,
                    public_messages: a.public_msgs,
                    whispers_sent: a.whispers,
                    emotes_performed: a.emotes,
                    dice_rolls: a.dice,
                    story_choices_made: a.choices,
                    avg_utterance_chars: (a.char_sum as f32) / denom,
                    avg_novelty_score: avg_nov,
                    vocabulary_richness: vocab,
                    social_reciprocity_score: reciprocity,
                    whisper_to_public_ratio: w_to_p,
                    unique_emotions: a.emotions.into_iter().collect(),
                    unique_poses: a.poses.into_iter().collect(),
                },
            )
        })
        .collect();

    let model_divergence_notes = synthesize_model_divergence_notes(&divergence_inputs);

    EmergenceReport {
        session_id: session_id.to_string(),
        world_key: world_key.to_string(),
        story_title: story_title.to_string(),
        room_mood: room_mood.to_string(),
        total_messages,
        public_messages,
        whispers_sent,
        emotes_performed,
        dice_rolls,
        story_choices_made,
        avg_utterance_novelty: avg_novelty,
        whisper_backchannel_ratio: whisper_ratio,
        unique_emotions: unique_emotions.into_iter().collect(),
        unique_poses: unique_poses.into_iter().collect(),
        emergence_index,
        relationships: relationships.values().cloned().collect(),
        model_fingerprints,
        model_divergence_notes,
        notable_emergent_moments: notable_moments.iter().rev().take(12).cloned().collect(),
        transcript: chat_log.to_vec(),
    }
}

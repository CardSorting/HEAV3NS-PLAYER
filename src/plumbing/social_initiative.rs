// [LAYER: PLUMBING]
//! Pure Conversational Gravity & Emergent Turn Initiative Math (0% I/O, 0 `.unwrap()`).
//!
//! Instead of rigid mechanical round-robin speaking order, computes which inhabiting persona
//! feels the strongest natural urge to respond next based on:
//!   - Direct name mention or whisper targeting (`+0.55`)
//!   - Lexical trigger resonance with `speech_register.social_triggers` (`+0.35`)
//!   - Pairwise chemistry bond with the previous speaker (`+0.20`)
//!   - Persona `behavioral_priors.talkativeness`
//!   - Anti-monopolization cooldown so quiet characters still break silence organically!

use std::collections::BTreeSet;

/// Minimal pure candidate projection passed into conversational initiative scoring.
#[derive(Debug, Clone)]
pub struct InitiativeCandidate<'a> {
    pub persona_id: &'a str,
    pub display_name: &'a str,
    pub hero_id: &'a str,
    pub talkativeness: f32,
    pub social_triggers: &'a [String],
    pub bonded_hero_ids: &'a [&'a str],
    pub turns_spoken_recently: u32,
    pub spoke_last_turn: bool,
}

/// Context of the most recent conversational event in the room.
#[derive(Debug, Clone, Default)]
pub struct LastUtteranceCue<'a> {
    pub speaker_id: &'a str,
    pub speaker_hero_id: &'a str,
    pub recipient_name: Option<&'a str>,
    pub text: &'a str,
    pub is_whisper: bool,
}

fn word_set(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .map(|w| w.to_ascii_lowercase())
        .filter(|w| w.len() >= 3)
        .collect()
}

/// Scores a single candidate's natural conversational initiative (`0.0..=2.0`).
pub fn score_conversational_initiative(
    cand: &InitiativeCandidate<'_>,
    cue: &LastUtteranceCue<'_>,
    round_index: u32,
) -> f32 {
    if cand.spoke_last_turn {
        return 0.05; // Never speak twice in a row when companions are present
    }

    let mut score = 0.25 + cand.talkativeness.clamp(0.1, 1.0) * 0.40;
    let lower_text = cue.text.to_ascii_lowercase();
    let lower_name = cand.display_name.to_ascii_lowercase();
    let first_word = lower_name.split_whitespace().next().unwrap_or(&lower_name);

    // 1. Direct whisper target or name mention creates strong pull to reply!
    if cue
        .recipient_name
        .map(|r| r.eq_ignore_ascii_case(cand.display_name))
        .unwrap_or(false)
    {
        score += if cue.is_whisper { 0.65 } else { 0.50 };
    } else if !first_word.is_empty() && lower_text.contains(first_word) {
        score += 0.45;
    }

    // 2. Social trigger resonance with what was just said
    let cue_words = word_set(cue.text);
    let trigger_hit = cand.social_triggers.iter().any(|t| {
        word_set(t).intersection(&cue_words).next().is_some()
    });
    if trigger_hit {
        score += 0.32;
    }

    // 3. Pairwise chemistry hook with previous speaker
    if !cue.speaker_hero_id.is_empty()
        && cand
            .bonded_hero_ids
            .iter()
            .any(|h| h.eq_ignore_ascii_case(cue.speaker_hero_id))
    {
        score += 0.18;
    }

    // 4. Anti-monopolization fairness: boost quieter inhabitants who haven't spoken much
    let penalty = (cand.turns_spoken_recently as f32) * 0.22;
    let silence_bonus = if cand.turns_spoken_recently == 0 && round_index >= 1 {
        0.24
    } else {
        0.0
    };
    (score + silence_bonus - penalty).clamp(0.02, 2.0)
}

/// Selects the highest-initiative next speaker index among `candidates`, incorporating optional
/// per-candidate `(has_open_thread_with_last_speaker, social_energy)` boosts for long-lived pacing.
pub fn select_next_emergent_speaker_with_threads(
    candidates: &[InitiativeCandidate<'_>],
    thread_and_energy: &[(bool, f32)],
    cue: &LastUtteranceCue<'_>,
    round_index: u32,
) -> usize {
    if candidates.is_empty() {
        return 0;
    }
    let mut best_idx = 0usize;
    let mut best_score = f32::NEG_INFINITY;
    for (idx, cand) in candidates.iter().enumerate() {
        let base = score_conversational_initiative(cand, cue, round_index);
        let (has_thread, energy) = thread_and_energy.get(idx).copied().unwrap_or((false, 0.85));
        let thread_boost = if has_thread && !cand.spoke_last_turn {
            0.28
        } else {
            0.0
        };
        let energy_scale = 0.78 + energy.clamp(0.15, 1.0) * 0.22;
        let final_score = (base + thread_boost) * energy_scale;
        if final_score > best_score {
            best_score = final_score;
            best_idx = idx;
        }
    }
    best_idx
}

/// Selects the highest-initiative next speaker index among `candidates`.
pub fn select_next_emergent_speaker(
    candidates: &[InitiativeCandidate<'_>],
    cue: &LastUtteranceCue<'_>,
    round_index: u32,
) -> usize {
    select_next_emergent_speaker_with_threads(candidates, &[], cue, round_index)
}

/// Extracts the most expressive content keyword from an utterance so the next persona can
/// organically weave a topic callback into their response.
pub fn extract_topic_callback(text: &str) -> Option<String> {
    const STOP: &[&str] = &[
        "about", "after", "again", "against", "because", "before", "being", "between", "could",
        "everyone", "everything", "feels", "first", "honestly", "lantern", "maybe", "might",
        "night", "other", "really", "right", "sharing", "should", "since", "something", "speaking",
        "still", "their", "there", "these", "think", "those", "through", "tonight", "under",
        "watching", "where", "which", "while", "would", "yourself",
    ];
    text.split(|c: char| !c.is_alphanumeric())
        .map(|w| w.trim())
        .filter(|w| w.len() >= 5)
        .find(|w| {
            let low = w.to_ascii_lowercase();
            !STOP.contains(&low.as_str())
        })
        .map(|w| w.to_ascii_lowercase())
}

// [LAYER: PLUMBING]
//! Pure Quantitative Emergence & Behavioral Analytics Math (0% I/O, 0 `.unwrap()`).
//!
//! Computes live emergence metrics across inhabiting AI personas & models:
//!   - Utterance lexical novelty (1.0 - max Jaccard token overlap against recent history)
//!   - Social reciprocity & whisper backchannel ratio
//!   - Emotional variance & mood contagion
//!   - Per-model behavioral fingerprints (comparing e.g. `Muse-Glimmer-1.5-30B-NVFP4` vs other models!)

use std::collections::BTreeSet;

/// Tokenizes text into lowercase alphanumeric words for fast novelty & repetition analysis.
pub fn tokenize_words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .map(|w| w.trim().to_ascii_lowercase())
        .filter(|w| w.len() >= 2)
        .collect()
}

/// Computes Jaccard similarity in `[0.0, 1.0]` between two texts.
pub fn jaccard_similarity(a: &str, b: &str) -> f32 {
    let sa = tokenize_words(a);
    let sb = tokenize_words(b);
    if sa.is_empty() && sb.is_empty() {
        return 0.0;
    }
    let inter = sa.intersection(&sb).count() as f32;
    let union = sa.union(&sb).count().max(1) as f32;
    inter / union
}

/// Computes lexical novelty of `candidate` against a window of recent utterances (`1.0` = completely fresh).
pub fn compute_utterance_novelty(candidate: &str, recent_utterances: &[String]) -> f32 {
    if candidate.trim().is_empty() {
        return 0.0;
    }
    if recent_utterances.is_empty() {
        return 1.0;
    }
    let max_sim = recent_utterances
        .iter()
        .map(|prev| jaccard_similarity(candidate, prev))
        .fold(0.0f32, f32::max);
    (1.0 - max_sim).clamp(0.0, 1.0)
}

/// Classifies an emergent relationship stage from affinity `[-1.0, 1.0]`, trust `[0.0, 1.0]`, and turns.
pub fn classify_relationship_label(affinity: f32, trust: f32, interactions: u32) -> &'static str {
    if interactions == 0 {
        "Stranger"
    } else if affinity >= 0.65 && trust >= 0.65 {
        "Kindred Spirit"
    } else if affinity >= 0.35 && trust >= 0.50 {
        "Confidant"
    } else if affinity >= 0.15 {
        "Friendly Acquaintance"
    } else if affinity <= -0.35 && trust < 0.35 {
        "Tense Rival"
    } else if affinity <= -0.15 {
        "Wary Foil"
    } else if interactions >= 3 && trust >= 0.55 {
        "Co-Conspirator"
    } else {
        "Curious Stranger"
    }
}

/// Computes a bounded emergence richness index in `[0.0, 1.0]` synthesizing novelty, reciprocity,
/// emotional diversity, spatial dynamism, and narrative progression.
pub fn compute_emergence_index(
    avg_novelty: f32,
    whisper_ratio: f32,
    unique_emotions: usize,
    unique_poses: usize,
    narrative_events: usize,
) -> f32 {
    let novelty_term = avg_novelty.clamp(0.0, 1.0) * 0.38;
    let backchannel_term = (whisper_ratio * 2.5).min(1.0) * 0.15;
    let emotion_term = ((unique_emotions as f32) / 5.0).min(1.0) * 0.17;
    let pose_term = ((unique_poses as f32) / 5.0).min(1.0) * 0.15;
    let story_term = ((narrative_events as f32) / 4.0).min(1.0) * 0.15;
    (novelty_term + backchannel_term + emotion_term + pose_term + story_term).clamp(0.0, 1.0)
}

/// Computes content-word lexical richness (type-token ratio of words len >= 3) in `[0.0, 1.0]`.
pub fn compute_vocabulary_richness(utterances: &[String]) -> f32 {
    let mut total = 0usize;
    let mut unique = BTreeSet::new();
    for u in utterances {
        for raw in u.split(|c: char| !c.is_alphanumeric()) {
            let w = raw.trim().to_ascii_lowercase();
            if w.len() >= 3 {
                total += 1;
                unique.insert(w);
            }
        }
    }
    if total == 0 {
        return 0.0;
    }
    ((unique.len() as f32) / (total as f32)).clamp(0.0, 1.0)
}

/// Computes social reciprocity in `[0.0, 1.0]`: the fraction of utterances that directly address
/// another inhabitant by name or invite a response with a question.
pub fn compute_social_reciprocity(utterances: &[String], inhabitant_names: &[String]) -> f32 {
    if utterances.is_empty() {
        return 0.0;
    }
    let lowered_tokens: Vec<String> = inhabitant_names
        .iter()
        .filter_map(|n| n.split_whitespace().next())
        .map(|w| w.to_ascii_lowercase())
        .filter(|w| w.len() >= 2)
        .collect();

    let interactive = utterances
        .iter()
        .filter(|u| {
            let low = u.to_ascii_lowercase();
            let mentions_someone = lowered_tokens.iter().any(|tok| low.contains(tok));
            mentions_someone || u.contains('?')
        })
        .count();
    ((interactive as f32) / (utterances.len() as f32)).clamp(0.0, 1.0)
}

/// Computes nuanced bidirectional `(affinity_delta, trust_delta)` for a social exchange so
/// relationships can naturally develop warmth, co-conspirator candor, OR playful rivalry/friction
/// rather than climbing monotonically upward.
pub fn compute_relationship_delta(
    emotion: &str,
    novelty: f32,
    is_whisper: bool,
    text: &str,
) -> (f32, f32) {
    let low_emo = emotion.to_ascii_lowercase();
    let low_txt = text.to_ascii_lowercase();
    let has_friction = low_txt.contains("doubt")
        || low_txt.contains("improbable")
        || low_txt.contains("hiding")
        || low_txt.contains("rival")
        || low_txt.contains("disagree")
        || low_txt.contains("truce")
        || low_txt.contains("suspect");
    let is_guarded = low_emo.contains("guarded")
        || low_emo.contains("deadpan")
        || low_emo.contains("watchful")
        || low_emo.contains("analytical");

    if is_whisper {
        let aff = if has_friction { 0.04 } else { 0.11 };
        let trust = if novelty >= 0.40 { 0.14 } else { 0.09 };
        return (aff, trust);
    }
    if has_friction && is_guarded {
        // Creative friction: affinity cools slightly while candid debate can still build respect/trust!
        return (-0.05, 0.04);
    }
    if has_friction {
        return (-0.02, 0.05);
    }
    let aff = if novelty >= 0.45 { 0.08 } else { 0.03 };
    let trust = if is_guarded { 0.03 } else { 0.06 };
    (aff, trust)
}

/// Synthesizes human-readable cross-model behavioral divergence insights from per-model stats:
/// `(model_id, avg_novelty, vocab_richness, whisper_to_public_ratio, unique_emotions_count)`.
pub fn synthesize_model_divergence_notes(
    stats: &[(String, f32, f32, f32, usize)],
) -> Vec<String> {
    if stats.is_empty() {
        return Vec::new();
    }
    if stats.len() == 1 {
        let (m, nov, vocab, wr, emo) = &stats[0];
        return vec![format!(
            "Single-model baseline ({m}): avg_novelty={nov:.2}, vocab_richness={vocab:.2}, whisper_ratio={wr:.2}, emotional_range={emo}"
        )];
    }

    let mut notes = Vec::new();

    if let (Some(hi), Some(lo)) = (
        stats
            .iter()
            .max_by(|a, b| a.1.total_cmp(&b.1)),
        stats
            .iter()
            .min_by(|a, b| a.1.total_cmp(&b.1)),
    ) {
        if hi.0 != lo.0 {
            notes.push(format!(
                "Lexical novelty spread: {} led ({:.2}) vs {} ({:.2}), delta={:.2}",
                hi.0,
                hi.1,
                lo.0,
                lo.1,
                (hi.1 - lo.1).abs()
            ));
        }
    }

    if let (Some(hi), Some(lo)) = (
        stats
            .iter()
            .max_by(|a, b| a.3.total_cmp(&b.3)),
        stats
            .iter()
            .min_by(|a, b| a.3.total_cmp(&b.3)),
    ) {
        if hi.0 != lo.0 && (hi.3 - lo.3).abs() >= 0.05 {
            notes.push(format!(
                "Backchannel conspiracy divergence: {} favored private whispers ({:.2}x) while {} favored open town banter ({:.2}x)",
                hi.0, hi.3, lo.0, lo.3
            ));
        }
    }

    if let (Some(hi), Some(lo)) = (
        stats
            .iter()
            .max_by(|a, b| a.2.total_cmp(&b.2)),
        stats
            .iter()
            .min_by(|a, b| a.2.total_cmp(&b.2)),
    ) {
        if hi.0 != lo.0 {
            notes.push(format!(
                "Vocabulary richness divergence: {} ({:.2}) vs {} ({:.2}); widest emotional register: {}",
                hi.0,
                hi.2,
                lo.0,
                lo.2,
                stats
                    .iter()
                    .max_by_key(|s| s.4)
                    .map(|s| format!("{} ({} emotions)", s.0, s.4))
                    .unwrap_or_default()
            ));
        }
    }

    notes
}

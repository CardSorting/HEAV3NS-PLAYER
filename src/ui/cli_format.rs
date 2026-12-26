// [LAYER: UI]
//! Approachable Human-Readable CLI Formatters for Emergent Scene Transcripts &
//! Character Psychological/Behavioral Dossiers (`< 140` lines, Tier-1 clean, 0 `.unwrap()`).

use crate::domain::persona_types::AgentPersona;
use crate::domain::replay_types::SocialSceneSummary;
use crate::domain::silo_types::{CharacterMemoryRecord, CharacterMemoryTier, PersonaSiloSummary};
use crate::plumbing::affect_and_rhythm::ConversationBeat;

fn meter_bar(value_0_to_1: f32, width: usize) -> String {
    let clamped = value_0_to_1.clamp(0.0, 1.0);
    let filled = ((clamped * (width as f32)).round() as usize).min(width);
    format!(
        "[{}{}]",
        "#".repeat(filled),
        "-".repeat(width.saturating_sub(filled))
    )
}

/// Prints a crisp theater-style transcript, relationship graph, per-model fingerprints,
/// and cross-model divergence notes for an emergent roleplay scene.
pub fn print_readable_scene_transcript(summary: &SocialSceneSummary) {
    let e = &summary.emergence;
    let final_beat = ConversationBeat::for_message_count(e.total_messages);
    println!(
        "=== HEAV3NS-PLAYER EMERGENT SCENE TRANSCRIPT ===\n\
         Story : {} ({}, mood={}, beat={})\n\
         Stats : ticks={} turns={} msgs={} (public={} whispers={} emotes={} dice={} choices={}) emergence_index={:.2}\n",
        e.story_title,
        e.world_key,
        e.room_mood,
        final_beat.as_str(),
        summary.total_ticks,
        summary.persona_turns_executed,
        e.total_messages,
        e.public_messages,
        e.whispers_sent,
        e.emotes_performed,
        e.dice_rolls,
        e.story_choices_made,
        e.emergence_index
    );
    for m in &e.transcript {
        let ch = match &m.recipient_name {
            Some(r) => format!("WHISPER->{r}"),
            None => format!("{:?}", m.channel),
        };
        println!(
            "  [t{:03}] {} ({} · {}) [{}]: {}",
            m.tick, m.speaker_name, m.speaker_model, m.emotion, ch, m.text
        );
    }
    if !e.relationships.is_empty() {
        println!("\n--- Emergent Relationships ---");
        for r in &e.relationships {
            println!(
                "  {} -> {} [{}] (affinity={:+.2}, trust={:.2}, turns={})",
                r.from_persona, r.to_persona, r.relationship_label, r.affinity, r.trust, r.interactions
            );
        }
    }
    if !e.model_fingerprints.is_empty() {
        println!("\n--- Cross-Model Behavioral Fingerprints ---");
        for fp in e.model_fingerprints.values() {
            println!(
                "  {} | turns={} novelty={:.2} vocab={:.2} reciprocity={:.2} whisper/pub={:.2} emotions={}",
                fp.model_id,
                fp.total_turns,
                fp.avg_novelty_score,
                fp.vocabulary_richness,
                fp.social_reciprocity_score,
                fp.whisper_to_public_ratio,
                fp.unique_emotions.len()
            );
        }
    }
    if !e.model_divergence_notes.is_empty() {
        println!("\n--- Cross-Model Divergence Insights ---");
        for note in &e.model_divergence_notes {
            println!("  * {note}");
        }
    }
}

/// Prints a world-class Character Psychological & Behavioral Dossier for an inhabiting persona.
pub fn print_persona_dossier(
    persona: &AgentPersona,
    s: &PersonaSiloSummary,
    memories: &[CharacterMemoryRecord],
) {
    let aff = &s.affective_state;
    println!("=== HEAV3NS-PLAYER CHARACTER PSYCHOLOGICAL DOSSIER ===");
    println!(
        "Character : {} ({} · {}) | Model: {}",
        persona.display_name, persona.hero_id, persona.class_title, s.model_id
    );
    println!(
        "Archetype : {} | Personal Space: {:.0} cm | Wanderlust: {:.2}",
        persona.archetype,
        persona.behavioral_priors.personal_space_cm,
        persona.behavioral_priors.wanderlust
    );
    println!(
        "Affective : {} | Valence {:+.2} {} | Arousal {:+.2} | Dominance {:+.2}",
        aff.dominant_emotion,
        aff.valence,
        meter_bar((aff.valence + 1.0) * 0.5, 10),
        aff.arousal,
        aff.dominance
    );
    println!(
        "Energy    : {:.2} {} | Mood Arc: {}",
        aff.social_energy,
        meter_bar(aff.social_energy, 10),
        aff.recent_mood_arc.join(" -> ")
    );
    println!(
        "Safety    : PaddedRoom={:?} | SoulVault={} (ok={}) | ChainsOK={} | GLXBShards={}/{} (ok={})",
        s.isolation_tier,
        s.soul_integrity_hash,
        s.soul_integrity_verified,
        s.chain_verified,
        s.context_pool.active_shards,
        s.context_pool.shard_count,
        s.context_pool.shards_sha256_verified
    );
    println!(
        "Memory    : total={} pinned={} whispers={} monologues={} reflections={} consolidations={} recalls={}",
        s.total_memories,
        s.pinned_anchors,
        s.secret_whispers,
        s.inner_monologues,
        s.semantic_summaries,
        s.consolidations,
        s.total_recalls
    );
    if !s.open_threads.is_empty() {
        println!("\n--- Active Unresolved Threads ({}) ---", s.open_threads.len());
        for t in s.open_threads.iter().take(5) {
            let tag = if t.is_whisper { "WHISPER" } else { "THREAD" };
            println!(
                "  [{tag} · urgency={:.2}] with {} ({}): {}",
                t.urgency, t.partner_name, t.motif, t.excerpt
            );
        }
    }
    let reflections: Vec<&CharacterMemoryRecord> = memories
        .iter()
        .filter(|m| m.tier == CharacterMemoryTier::SemanticSummary)
        .collect();
    if !reflections.is_empty() {
        println!("\n--- Stanford-Style Character Reflections ({}) ---", reflections.len());
        for r in reflections.iter().rev().take(3) {
            println!("  * {}", r.content);
        }
    }
    if !persona.bond_seeds.is_empty() {
        println!("\n--- Pairwise Chemistry Seeds ---");
        for b in &persona.bond_seeds {
            println!(
                "  -> {} [{}] (aff={:+.2}, trust={:.2}): {}",
                b.partner_hero_id, b.dynamic_label, b.initial_affinity, b.initial_trust, b.banter_hook
            );
        }
    }
}

/// Prints a compact side-by-side Cross-Model Behavioral Scorecard (`heav3ns-player compare`).
pub fn print_model_comparison_scorecard(summary: &SocialSceneSummary) {
    let e = &summary.emergence;
    println!("=== HEAV3NS-PLAYER CROSS-MODEL BEHAVIORAL SCORECARD ===");
    println!(
        "Experiment : {} ({}, mood={}) | Messages={} | Emergence={:.3}\n",
        e.story_title, e.world_key, e.room_mood, e.total_messages, e.emergence_index
    );
    println!(
        "{:<42} {:>5} {:>7} {:>6} {:>6} {:>7} {:>5}",
        "MODEL", "TURNS", "NOVELTY", "VOCAB", "RECIP", "W/PUB", "EMOS"
    );
    println!("{}", "-".repeat(86));
    for fp in e.model_fingerprints.values() {
        println!(
            "{:<42} {:>5} {:>7.2} {:>6.2} {:>6.2} {:>7.2} {:>5}",
            fp.model_id.chars().take(42).collect::<String>(),
            fp.total_turns,
            fp.avg_novelty_score,
            fp.vocabulary_richness,
            fp.social_reciprocity_score,
            fp.whisper_to_public_ratio,
            fp.unique_emotions.len()
        );
    }
    if !e.model_divergence_notes.is_empty() {
        println!("\n--- Key Divergence Insights ---");
        for note in &e.model_divergence_notes {
            println!("  * {note}");
        }
    }
}

/// Prints the complete self-documenting HTTP route catalog (`heav3ns-player routes`).
pub fn print_routes_catalog(routes: &[(&str, &str, &str)]) {
    println!("=== HEAV3NS-PLAYER HTTP CONTROL PLANE ROUTES ({}) ===", routes.len());
    println!("{:<10} {:<52} {}", "METHOD", "PATH", "DESCRIPTION");
    println!("{}", "-".repeat(102));
    for (method, path, desc) in routes {
        println!("{:<10} {:<52} {}", method, path, desc);
    }
}

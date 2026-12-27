// [LAYER: PLUMBING]
//! Pure Long-Lived Behavioral Affective Engine (Mehrabian PAD), Conversational Beat Machine,
//! Open-Thread / Commitment Tracker, Stanford-Style Reflection Distillation, and Persona-Voiced
//! Loop-Breaker Catalysts (0% I/O, 0 `.unwrap()`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Persistent Mehrabian PAD (Pleasure-Arousal-Dominance) affective state + social energy per character.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AffectiveState {
    pub valence: f32,
    pub arousal: f32,
    pub dominance: f32,
    pub social_energy: f32,
    pub dominant_emotion: String,
    #[serde(default)]
    pub recent_mood_arc: Vec<String>,
}

impl Default for AffectiveState {
    fn default() -> Self {
        Self::baseline_for_hero("elsword")
    }
}

impl AffectiveState {
    /// Returns the authentic resting emotional baseline `(valence, arousal, dominance)` for each Elrios hero.
    pub fn baseline_tuple(hero_id: &str) -> (f32, f32, f32) {
        match hero_id.to_ascii_lowercase().as_str() {
            "aisha" => (0.30, 0.42, 0.45),
            "raven" => (-0.05, -0.25, 0.35),
            "eve" => (0.08, -0.35, 0.50),
            "rena" => (0.48, 0.05, 0.18),
            "elesis" => (0.35, 0.45, 0.62),
            "ara" => (0.55, 0.36, 0.10),
            "chung" => (0.40, 0.20, 0.22),
            _ => (0.52, 0.55, 0.38),
        }
    }

    pub fn baseline_for_hero(hero_id: &str) -> Self {
        let (v, a, d) = Self::baseline_tuple(hero_id);
        let emo = resolve_hero_emotion(hero_id, v, a, d).to_string();
        Self {
            valence: v,
            arousal: a,
            dominance: d,
            social_energy: 0.85,
            dominant_emotion: emo.clone(),
            recent_mood_arc: vec![emo],
        }
    }

    /// Applies an event impulse `(dv, da, dd)` with smooth homeostatic drift back toward the hero's baseline.
    pub fn apply_impulse(
        &mut self,
        hero_id: &str,
        dv: f32,
        da: f32,
        dd: f32,
        energy_delta: f32,
    ) {
        let (bv, ba, bd) = Self::baseline_tuple(hero_id);
        // 12% gentle homeostatic pull toward baseline + bounded event impulse
        self.valence = (self.valence + (bv - self.valence) * 0.12 + dv).clamp(-1.0, 1.0);
        self.arousal = (self.arousal + (ba - self.arousal) * 0.12 + da).clamp(-1.0, 1.0);
        self.dominance = (self.dominance + (bd - self.dominance) * 0.12 + dd).clamp(-1.0, 1.0);
        self.social_energy =
            (self.social_energy + (0.75 - self.social_energy) * 0.10 + energy_delta)
                .clamp(0.15, 1.0);

        let next_emo = resolve_hero_emotion(hero_id, self.valence, self.arousal, self.dominance);
        self.dominant_emotion = next_emo.to_string();
        if self.recent_mood_arc.last().map(String::as_str) != Some(next_emo) {
            self.recent_mood_arc.push(next_emo.to_string());
            if self.recent_mood_arc.len() > 6 {
                let excess = self.recent_mood_arc.len() - 6;
                self.recent_mood_arc.drain(0..excess);
            }
        }
    }

    /// Renders a compact prompt anchor for Modal `HEAV3NS-FLOW` and offline roleplay synthesis.
    pub fn render_prompt_anchor(&self) -> String {
        format!(
            "[AFFECTIVE_STATE: emotion={} valence={:+.2} arousal={:+.2} dominance={:+.2} social_energy={:.2} arc={}]",
            self.dominant_emotion,
            self.valence,
            self.arousal,
            self.dominance,
            self.social_energy,
            self.recent_mood_arc.join("->")
        )
    }
}

/// Maps a continuous PAD coordinate `(valence, arousal, dominance)` into an authentic hero-specific emotion.
pub fn resolve_hero_emotion(hero_id: &str, v: f32, a: f32, d: f32) -> &'static str {
    match hero_id.to_ascii_lowercase().as_str() {
        "aisha" => {
            if v >= 0.35 && a >= 0.30 {
                "theatrical"
            } else if d >= 0.45 && a >= 0.15 {
                "mischievous"
            } else if v >= 0.10 {
                "fascinated"
            } else {
                "intrigued"
            }
        }
        "raven" => {
            if v >= 0.20 && a <= 0.05 {
                "dryly amused"
            } else if v < -0.15 {
                "guarded"
            } else if a >= 0.15 {
                "watchful"
            } else {
                "contemplative"
            }
        }
        "eve" => {
            if a >= 0.15 {
                "curious"
            } else if v >= 0.25 {
                "serene"
            } else if d >= 0.50 {
                "deadpan"
            } else {
                "analytical"
            }
        }
        "rena" => {
            if v >= 0.45 && a >= 0.15 {
                "warm"
            } else if v < 0.15 {
                "wistful"
            } else if a <= 0.0 {
                "serene"
            } else {
                "empathetic"
            }
        }
        "elesis" => {
            if a >= 0.45 && d >= 0.55 {
                "bold"
            } else if v >= 0.40 {
                "playful"
            } else if a >= 0.25 {
                "spirited"
            } else {
                "amused"
            }
        }
        "ara" => {
            if v >= 0.50 && a >= 0.30 {
                "delighted"
            } else if a >= 0.15 {
                "whimsical"
            } else if v >= 0.25 {
                "earnest"
            } else {
                "thoughtful"
            }
        }
        "chung" => {
            if v >= 0.45 && a >= 0.20 {
                "hopeful"
            } else if v >= 0.30 {
                "warm"
            } else if a >= 0.10 {
                "attentive"
            } else {
                "sincere"
            }
        }
        _ => {
            if a >= 0.50 {
                "determined"
            } else if v >= 0.45 {
                "cheerful"
            } else if a >= 0.20 {
                "curious"
            } else {
                "earnest"
            }
        }
    }
}

/// Unresolved conversational thread (open question, unanswered whisper, or story mystery) tracked per silo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationalThread {
    pub thread_id: String,
    pub partner_name: String,
    pub motif: String,
    pub excerpt: String,
    pub opened_tick: u64,
    pub urgency: f32,
    pub is_whisper: bool,
    pub resolved: bool,
}

/// Detects whether an overheard line or private whisper opens a memorable unresolved conversational thread.
pub fn detect_open_thread(
    speaker_name: &str,
    text: &str,
    is_whisper: bool,
    tick: u64,
) -> Option<ConversationalThread> {
    let lower = text.to_ascii_lowercase();
    const MOTIFS: &[&str] = &[
        "cipher", "pact", "secret", "oath", "lantern", "velder", "nasod", "hamel", "prophecy",
        "footnote", "melody", "promise", "truth", "shadow", "rune", "starlight",
    ];
    let found_motif = MOTIFS
        .iter()
        .find(|m| lower.contains(**m))
        .map(|m| (*m).to_string());
    let has_question = text.contains('?');

    if !is_whisper && !has_question && found_motif.is_none() {
        return None;
    }
    let motif = found_motif.unwrap_or_else(|| {
        if is_whisper {
            "whispered_confidence".to_string()
        } else {
            "open_question".to_string()
        }
    });
    let urgency = if is_whisper {
        0.90
    } else if has_question {
        0.72
    } else {
        0.58
    };
    Some(ConversationalThread {
        thread_id: format!("thr_{tick}_{}", speaker_name.to_ascii_lowercase()),
        partner_name: speaker_name.to_string(),
        motif,
        excerpt: text.chars().take(96).collect(),
        opened_tick: tick,
        urgency,
        is_whisper,
        resolved: false,
    })
}

/// Computes a nuanced Mehrabian PAD + social-energy impulse `(dv, da, dd, de)` from a witnessed
/// utterance, incorporating emotional contagion, warmth vs. friction cues, direct-address salience,
/// and current relationship affinity with the speaker.
pub fn compute_witnessed_affect_impulse(
    text: &str,
    speaker_emotion: &str,
    is_whisper: bool,
    is_fate_or_choice: bool,
    directly_addressed: bool,
    partner_affinity: f32,
) -> (f32, f32, f32, f32) {
    let low = text.to_ascii_lowercase();
    let emo = speaker_emotion.to_ascii_lowercase();

    const WARM_CUES: &[&str] = &[
        "thank", "glad", "trust", "laugh", "smile", "friend", "together", "kind", "cheers",
        "wonderful", "warm", "welcome",
    ];
    const FRICTION_CUES: &[&str] = &[
        "doubt", "hiding", "suspect", "disagree", "rival", "warning", "improbable", "truce",
        "careful", "betray", "lie",
    ];

    let warm_hit = WARM_CUES.iter().any(|w| low.contains(*w));
    let friction_hit = FRICTION_CUES.iter().any(|w| low.contains(*w));

    let (mut dv, mut da, mut dd, mut de): (f32, f32, f32, f32) = if is_whisper {
        (0.05, 0.14, 0.04, 0.04)
    } else if is_fate_or_choice {
        (0.07, 0.20, 0.06, 0.05)
    } else {
        (0.03, 0.04, 0.01, 0.06)
    };

    if warm_hit {
        dv += 0.08;
        de += 0.03;
    }
    if friction_hit {
        dv -= 0.11;
        da += 0.09;
        dd += 0.07;
        de -= 0.04;
    }

    // Emotional contagion from the speaker's visible expression
    if emo.contains("guarded") || emo.contains("wistful") {
        dv -= 0.04;
        da -= 0.02;
    } else if emo.contains("delighted")
        || emo.contains("warm")
        || emo.contains("cheerful")
        || emo.contains("playful")
    {
        dv += 0.04;
    } else if emo.contains("bold") || emo.contains("theatrical") || emo.contains("determined") {
        da += 0.05;
    }

    if directly_addressed {
        da += 0.07;
        dd += 0.03;
    }

    // Relationship valence modulation: trusted confidants lift mood; wary foils add tension
    dv += partner_affinity.clamp(-1.0, 1.0) * 0.04;
    (
        dv.clamp(-0.25, 0.25),
        da.clamp(-0.20, 0.30),
        dd.clamp(-0.20, 0.25),
        de.clamp(-0.12, 0.12),
    )
}

/// Returns `true` when `reply_text` naturally addresses or resolves an open `ConversationalThread`.
pub fn should_resolve_thread(
    thread: &ConversationalThread,
    reply_speaker: &str,
    reply_text: &str,
) -> bool {
    if thread.resolved {
        return false;
    }
    let low = reply_text.to_ascii_lowercase();
    let partner_low = thread.partner_name.to_ascii_lowercase();
    let partner_first = partner_low.split_whitespace().next().unwrap_or(&partner_low);
    let is_partner_speaking = reply_speaker.eq_ignore_ascii_case(&thread.partner_name);
    let mentions_partner =
        low.contains(&partner_low) || (!partner_first.is_empty() && low.contains(partner_first));

    let is_generic_motif =
        thread.motif == "whispered_confidence" || thread.motif == "open_question";
    if is_generic_motif {
        if mentions_partner && reply_text.trim().len() >= 18 {
            return true;
        }
        let excerpt_hit = thread
            .excerpt
            .split(|c: char| !c.is_alphanumeric())
            .map(|w| w.to_ascii_lowercase())
            .filter(|w| w.len() >= 5)
            .any(|w| low.contains(&w));
        return (is_partner_speaking || mentions_partner) && excerpt_hit;
    }

    let mentions_motif = low.contains(&thread.motif);
    (is_partner_speaking && mentions_motif) || (mentions_partner && mentions_motif)
}

/// Deduplicates `(partner_name, motif)` when inserting a new thread and prunes stale entries.
pub fn upsert_open_thread(
    threads: &mut Vec<ConversationalThread>,
    new_thr: ConversationalThread,
    current_tick: u64,
) {
    if let Some(existing) = threads.iter_mut().find(|t| {
        t.partner_name.eq_ignore_ascii_case(&new_thr.partner_name)
            && t.motif.eq_ignore_ascii_case(&new_thr.motif)
    }) {
        existing.excerpt = new_thr.excerpt;
        existing.opened_tick = new_thr.opened_tick;
        existing.urgency = existing.urgency.max(new_thr.urgency);
        existing.is_whisper = existing.is_whisper || new_thr.is_whisper;
        existing.resolved = false;
    } else {
        threads.push(new_thr);
    }
    prune_stale_threads(threads, current_tick);
}

/// Auto-expires ancient unresolved threads (`> 360` ticks old) and keeps the top 12 active threads.
pub fn prune_stale_threads(threads: &mut Vec<ConversationalThread>, current_tick: u64) {
    for t in threads.iter_mut() {
        if !t.resolved && current_tick.saturating_sub(t.opened_tick) > 360 {
            t.resolved = true;
        }
    }
    if threads.len() > 12 {
        threads.retain(|t| !t.resolved);
        if threads.len() > 12 {
            threads.sort_by(|a, b| {
                b.urgency
                    .total_cmp(&a.urgency)
                    .then_with(|| b.opened_tick.cmp(&a.opened_tick))
            });
            threads.truncate(12);
        }
    }
}

/// Compact behavioral cues parsed from a turn's `social_context_summary` for synthesis alignment.
#[derive(Debug, Clone, Default)]
pub struct TurnBehavioralCues {
    pub dominant_emotion: Option<String>,
    pub social_energy: Option<f32>,
    pub top_thread_partner: Option<String>,
    pub top_thread_motif: Option<String>,
    pub top_thread_is_whisper: bool,
}

/// Extracts live `[AFFECTIVE_STATE: ...]` and `[OPEN_THREADS: ...]` cues from a social brief.
pub fn parse_behavioral_cues(social_context_summary: &str) -> TurnBehavioralCues {
    let mut cues = TurnBehavioralCues::default();
    if let Some(start) = social_context_summary.find("[AFFECTIVE_STATE:") {
        let rest = &social_context_summary[start..];
        if let Some(end) = rest.find(']') {
            let body = &rest[..end];
            if let Some(e_pos) = body.find("emotion=") {
                let after = &body[e_pos + 8..];
                if let Some(v_pos) = after.find(" valence=") {
                    let emo = after[..v_pos].trim();
                    if !emo.is_empty() {
                        cues.dominant_emotion = Some(emo.to_string());
                    }
                }
            }
            if let Some(se_pos) = body.find("social_energy=") {
                let after = &body[se_pos + 14..];
                let num = after.split_whitespace().next().unwrap_or("");
                if let Ok(val) = num.parse::<f32>() {
                    cues.social_energy = Some(val.clamp(0.0, 1.0));
                }
            }
        }
    }
    if let Some(start) = social_context_summary.find("[OPEN_THREADS:") {
        let line = social_context_summary[start + 14..]
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .trim_end_matches(']');
        let first_entry = line.split('|').next().unwrap_or("").trim();
        cues.top_thread_is_whisper = first_entry.starts_with("whisper(");
        if let (Some(lp), Some(rp)) = (first_entry.find('('), first_entry.find(')')) {
            if rp > lp + 1 {
                cues.top_thread_partner = Some(first_entry[lp + 1..rp].trim().to_string());
            }
        }
        if let (Some(lb), Some(rb)) = (first_entry.find('['), first_entry.find(']')) {
            if rb > lb + 1 {
                cues.top_thread_motif = Some(first_entry[lb + 1..rb].trim().to_string());
            }
        }
    }
    cues
}

/// Renders active unresolved threads as a compact `[OPEN_THREADS]` prompt anchor.
pub fn render_open_threads_anchor(threads: &[ConversationalThread]) -> String {
    let open: Vec<String> = threads
        .iter()
        .filter(|t| !t.resolved)
        .take(3)
        .map(|t| {
            let tag = if t.is_whisper { "whisper" } else { "thread" };
            format!("{tag}({})[{}]: {}", t.partner_name, t.motif, t.excerpt)
        })
        .collect();
    if open.is_empty() {
        String::new()
    } else {
        format!("[OPEN_THREADS: {}]", open.join(" | "))
    }
}

/// Dramatic pacing beat across long-lived conversations so tone evolves instead of stalling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversationBeat {
    OpeningWarmth,
    CuriosityProbe,
    SecretUndercurrent,
    DramaticTwist,
    ReflectiveBonding,
}

impl ConversationBeat {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OpeningWarmth => "opening_warmth",
            Self::CuriosityProbe => "curiosity_probe",
            Self::SecretUndercurrent => "secret_undercurrent",
            Self::DramaticTwist => "dramatic_twist",
            Self::ReflectiveBonding => "reflective_bonding",
        }
    }

    pub fn for_message_count(total_messages: usize) -> Self {
        match (total_messages / 3) % 5 {
            0 => Self::OpeningWarmth,
            1 => Self::CuriosityProbe,
            2 => Self::SecretUndercurrent,
            3 => Self::DramaticTwist,
            _ => Self::ReflectiveBonding,
        }
    }
}

/// Generates a persona-voiced, non-repetitive catalyst line when a character's `ToolLoopBreaker` triggers.
pub fn synthesize_loop_breaker_catalyst(
    display_name: &str,
    signature_expr: &str,
    topic_affinity: &str,
    open_thread: Option<&ConversationalThread>,
    world_key: &str,
    tick: u64,
) -> String {
    let world_pretty = world_key.replace('_', " ");
    if let Some(thr) = open_thread {
        return format!(
            "{signature_expr} Hold on — we still haven't settled what {} hinted about '{}' here in {world_pretty}. Let's roll fate on it!",
            thr.partner_name, thr.motif
        );
    }
    match (tick / 7) % 3 {
        0 => format!(
            "{signature_expr} Before this circle goes quiet, I'm curious how {topic_affinity} looks to everyone else tonight in {world_pretty}."
        ),
        1 => format!(
            "*glances across the {world_pretty} lanterns* {display_name} here — let's turn the page and let a fresh fate roll steer {topic_affinity}!"
        ),
        _ => format!(
            "{signature_expr} Enough circling the same point — who here dares test their intuition on {topic_affinity}?"
        ),
    }
}

/// Synthesizes a Stanford-Generative-Agents-style high-salience reflection from distilled episodic memories.
pub fn synthesize_stanford_reflection(
    display_name: &str,
    distilled_items: &[(Option<String>, String, bool)],
    affect: &AffectiveState,
    world_key: &str,
    current_tick: u64,
) -> String {
    let mut partner_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut whisper_count = 0usize;
    for (subj, _txt, is_whisper) in distilled_items {
        if *is_whisper {
            whisper_count += 1;
        }
        if let Some(p) = subj {
            *partner_counts.entry(p.clone()).or_insert(0) += 1;
        }
    }
    let top_partner = partner_counts
        .into_iter()
        .max_by_key(|(_, c)| *c)
        .map(|(p, c)| format!("{p} ({c} exchanges)"))
        .unwrap_or_else(|| "the circle".to_string());
    let intimacy_note = if whisper_count > 0 {
        format!("including {whisper_count} quiet confidences")
    } else {
        "in open banter".to_string()
    };
    format!(
        "Reflection (tick {current_tick}, {world_key}): As {display_name}, I feel {} (valence={:+.2}) after {} moments centered on {top_partner}, {intimacy_note}.",
        affect.dominant_emotion,
        affect.valence,
        distilled_items.len()
    )
}

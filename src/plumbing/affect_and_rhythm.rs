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
        self.social_energy = (self.social_energy + energy_delta).clamp(0.15, 1.0);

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
    let mentions_motif = low.contains(&thread.motif);
    let mentions_partner = low.contains(&thread.partner_name.to_ascii_lowercase());
    (reply_speaker.eq_ignore_ascii_case(&thread.partner_name) && mentions_motif)
        || (mentions_partner && mentions_motif)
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

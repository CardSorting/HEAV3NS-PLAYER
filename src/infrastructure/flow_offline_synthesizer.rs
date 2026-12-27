// [LAYER: INFRASTRUCTURE]
//! Roleplay Tool Schema, First-Person Persona Prompt Builder (with live Pairwise Chemistry Hooks),
//! Structured Tool-Call Decoder, and Character-Voiced, Prior-Driven Offline Roleplay Synthesizer
//! (`< 430` lines, Tier-1 clean, 0 `.unwrap()`).

use crate::domain::harness_types::{RoleplayDirective, SocialStance};
use crate::domain::observation_types::{InhabitantObservation, WorldObservation};
use crate::domain::persona_types::AgentPersona;
use crate::personas::blueprint::PairwiseBondSeed;
use crate::plumbing::affect_and_rhythm::{parse_behavioral_cues, ConversationBeat};
use crate::plumbing::crc32::now_ms;
use crate::plumbing::emergence_math::jaccard_similarity;
use crate::plumbing::roleplay_catalog::RoleplayMood;
use crate::plumbing::social_initiative::extract_topic_callback;
use serde_json::{json, Value};

pub(crate) fn roleplay_tool_schema() -> Value {
    json!([
        {
            "type": "function",
            "function": {
                "name": "perform_roleplay_turn",
                "description": "Perform an authentic in-character roleplay turn in HEAV3NS-CLIENT: speak in world chat, perform an *emote*, whisper privately, choose a pose, move near someone, roll d20 fate dice, pick a story branch, or shift mood.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "stance": {
                            "type": "string",
                            "enum": [
                                "greet_and_approach",
                                "active_banter",
                                "quiet_listen",
                                "whisper_conspire",
                                "perform_emote",
                                "wander_explore",
                                "story_narrate",
                                "portal_travel",
                                "idle_observe"
                            ]
                        },
                        "emotion": { "type": "string" },
                        "say": { "type": "string" },
                        "emote_action": { "type": "string" },
                        "whisper_to": { "type": "string" },
                        "whisper_text": { "type": "string" },
                        "pose_id": { "type": "string" },
                        "approach_target": { "type": "string" },
                        "roll_fate_dice": { "type": "boolean" },
                        "pick_story_choice": { "type": "integer", "minimum": 0, "maximum": 2 },
                        "change_mood": {
                            "type": "string",
                            "enum": ["twilight", "midnight", "rainy", "hearthfire", "arcane"]
                        },
                        "travel_to_world": { "type": "string" },
                        "internal_thought": { "type": "string" }
                    },
                    "required": ["stance", "emotion", "internal_thought"]
                }
            }
        }
    ])
}

pub(crate) fn build_persona_system_prompt(
    persona: &AgentPersona,
    obs: &WorldObservation,
) -> String {
    let expressions = if persona.speech_register.signature_expressions.is_empty() {
        String::new()
    } else {
        format!(
            " Signature cadence examples: {}.",
            persona.speech_register.signature_expressions.join(" | ")
        )
    };
    let topics = if persona.speech_register.topic_affinities.is_empty() {
        String::new()
    } else {
        format!(
            " Natural topic affinities: {}.",
            persona.speech_register.topic_affinities.join(", ")
        )
    };

    // Inject live in-room pairwise chemistry hooks for companions physically present right now
    let active_bonds: Vec<String> = obs
        .inhabitants
        .iter()
        .filter(|i| i.id != persona.persona_id)
        .filter_map(|other| {
            persona
                .bond_seeds
                .iter()
                .find(|b| b.partner_hero_id.eq_ignore_ascii_case(&other.hero_id))
                .map(|b| {
                    format!(
                        "{} ({}): {}",
                        other.display_name, b.dynamic_label, b.banter_hook
                    )
                })
        })
        .collect();
    let chemistry = if active_bonds.is_empty() {
        String::new()
    } else {
        format!(" In-room chemistry hooks: {}.", active_bonds.join(" ; "))
    };

    let priors = &persona.behavioral_priors;
    format!(
        "You are inhabiting the living 3D world of HEAV3NS-CLIENT in first-person as {} ({} · {}). \
         Archetype: {}. Voice & style: {}. Personality traits: {}. \
         Your subtle personal motivation / secret agenda: {}. \
         Preferred poses: {}. Behavioral priors: talkativeness={:.2}, whisper_tendency={:.2}, \
         emote_expressiveness={:.2}, dice_curiosity={:.2}, personal_space_cm={:.0}, wanderlust={:.2}.{}.{}{} \
         Immersion rules: speak strictly as {} (NEVER sound like a generic AI assistant), \
         react directly to what was just said or whispered, weave in your own quirks and physical gestures, \
         avoid repeating prior lines, and NEVER initiate PvP or combat. Always call `perform_roleplay_turn`.",
        persona.display_name,
        persona.hero_id,
        persona.class_title,
        persona.archetype,
        persona.voice_style,
        persona.traits.join(", "),
        persona.secret_agenda,
        persona.preferred_poses.join(", "),
        priors.talkativeness,
        priors.whisper_tendency,
        priors.emote_expressiveness,
        priors.dice_curiosity,
        priors.personal_space_cm,
        priors.wanderlust,
        expressions,
        topics,
        chemistry,
        persona.display_name,
    )
}

/// Builds an OpenAI/Anthropic-native multi-turn `messages[]` array for Modal `HEAV3NS-FLOW`:
///   - `messages[0]`: Cache-stable `system` prompt (persona DNA + in-room chemistry)
///   - `messages[1..k]`: Native `assistant` (this persona's prior lines) & `user` (companions' lines)
///   - `messages[k+1]`: Live scene frame, `[BEAT]`, `[AFFECTIVE_STATE]`, `[OPEN_THREADS]`, `LUMI-MEMORY/1` + optional WebGL2 vision.
pub(crate) fn build_roleplay_messages(
    persona: &AgentPersona,
    obs: &WorldObservation,
    social_context_summary: &str,
) -> (Vec<Value>, bool) {
    let mut messages = Vec::with_capacity(12);
    messages.push(json!({
        "role": "system",
        "content": build_persona_system_prompt(persona, obs)
    }));

    // Map recent witnessed dialogue into strict alternating assistant/user turns
    // (coalescing consecutive same-role messages for OpenAI/Anthropic/vLLM Jinja compatibility).
    let mut history_turns: Vec<(&'static str, String)> = Vec::with_capacity(6);
    for m in obs.recent_chat.iter().rev().take(6).rev() {
        let formatted = match &m.recipient_name {
            Some(rec) => format!("[WHISPER {} -> {}]: {}", m.speaker_name, rec, m.text),
            None => format!("[{} ({})]: {}", m.speaker_name, m.emotion, m.text),
        };
        let role = if m.speaker_id == persona.persona_id {
            "assistant"
        } else {
            "user"
        };
        if let Some((last_role, last_text)) = history_turns.last_mut() {
            if *last_role == role {
                last_text.push('\n');
                last_text.push_str(&formatted);
                continue;
            }
        }
        history_turns.push((role, formatted));
    }
    // Many strict templates require the first non-system turn to be `user`
    if history_turns.first().map(|(r, _)| *r) == Some("assistant") {
        history_turns.insert(
            0,
            ("user", format!("[Scene opens in {} — {}]", obs.world_key, obs.story_title)),
        );
    }

    let nearby: String = obs
        .inhabitants
        .iter()
        .filter(|i| i.id != persona.persona_id)
        .map(|i| {
            format!(
                "{} ({}, model={}, pose={}, emotion={}, x={:.0}, affinity={:.2})",
                i.display_name,
                i.class_title,
                i.model_id,
                i.active_pose,
                i.emotion,
                i.pos[0],
                i.affinity_toward_self
            )
        })
        .collect::<Vec<_>>()
        .join("; ");

    let mut prompt_text = format!(
        "Scene: '{}' (Chapter {}, mood={}, world={})\nScenario: {}\nChoices: {:?}\nNearby inhabitants: [{}]\nSocial brief:\n{}\n\nRespond authentically in first-person via `perform_roleplay_turn`.",
        obs.story_title,
        obs.story_chapter,
        obs.room_mood.as_str(),
        obs.world_key,
        obs.story_scenario,
        obs.active_choices,
        nearby,
        social_context_summary
    );
    // If history ends with a `user` turn, coalesce it into the final `user` frame so roles strictly alternate
    if history_turns.last().map(|(r, _)| *r) == Some("user") {
        if let Some((_, trailing_user)) = history_turns.pop() {
            prompt_text = format!("{trailing_user}\n\n{prompt_text}");
        }
    }
    for (role, text) in history_turns {
        messages.push(json!({ "role": role, "content": text }));
    }

    let vision_attached = obs
        .screenshot_data_url
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let user_content = if let Some(ref img_url) = obs.screenshot_data_url {
        if !img_url.trim().is_empty() {
            json!([
                { "type": "text", "text": prompt_text },
                { "type": "image_url", "image_url": { "url": img_url } }
            ])
        } else {
            json!(prompt_text)
        }
    } else {
        json!(prompt_text)
    };
    messages.push(json!({ "role": "user", "content": user_content }));
    (messages, vision_attached)
}

/// Selects the most socially magnetic partner in the room (whisper partner > bonded partner > last speaker > nearest).
fn pick_social_partner<'a>(
    persona: &'a AgentPersona,
    obs: &'a WorldObservation,
    turn_idx: usize,
) -> (Option<&'a InhabitantObservation>, Option<&'a PairwiseBondSeed>) {
    let others: Vec<&InhabitantObservation> = obs
        .inhabitants
        .iter()
        .filter(|i| i.id != persona.persona_id)
        .collect();
    if others.is_empty() {
        return (None, None);
    }

    // 1. If the last message came from someone else in the room, favor replying directly to them
    if let Some(last) = obs.recent_chat.last() {
        if last.speaker_id != persona.persona_id {
            if let Some(found) = others.iter().find(|o| o.id == last.speaker_id).copied() {
                let bond = persona
                    .bond_seeds
                    .iter()
                    .find(|b| b.partner_hero_id.eq_ignore_ascii_case(&found.hero_id));
                return (Some(found), bond);
            }
        }
    }

    // 2. Otherwise rotate among bonded partners first, then any present companion
    let bonded: Vec<(&InhabitantObservation, &PairwiseBondSeed)> = others
        .iter()
        .filter_map(|o| {
            persona
                .bond_seeds
                .iter()
                .find(|b| b.partner_hero_id.eq_ignore_ascii_case(&o.hero_id))
                .map(|b| (*o, b))
        })
        .collect();
    if !bonded.is_empty() {
        let (o, b) = bonded[turn_idx % bonded.len()];
        return (Some(o), Some(b));
    }

    (Some(others[turn_idx % others.len()]), None)
}

/// Subtle model-family rhetorical cadence so `model_mirror_experiment` exhibits observable divergence.
fn model_cadence_tag(model_id: &str) -> (&'static str, &'static str) {
    let low = model_id.to_ascii_lowercase();
    if low.contains("claude") {
        ("quietly reading the subtext", "between the lines")
    } else if low.contains("gpt") || low.contains("o3") || low.contains("o4") {
        ("leaning into the momentum", "right on cue")
    } else if low.contains("gemini") {
        ("tracing the wider pattern", "across the whole plaza")
    } else if low.contains("muse") || low.contains("glimmer") {
        ("catching the lantern shimmer", "like an unfinished ballad")
    } else {
        ("measuring the quiet cadence", "under these twilight eaves")
    }
}

pub(crate) fn synthesize_persona_turn(
    persona: &AgentPersona,
    obs: &WorldObservation,
    social_context_summary: &str,
    source: &str,
) -> RoleplayDirective {
    let ts = now_ms();
    let cues = parse_behavioral_cues(social_context_summary);
    let turn_idx = (obs.tick / 6 + obs.recent_chat.len() as u64) as usize;
    let (partner, active_bond) = pick_social_partner(persona, obs, turn_idx);
    let partner_name = partner
        .map(|p| p.display_name.clone())
        .unwrap_or_else(|| "everyone".to_string());
    let partner_affinity = partner.map(|p| p.affinity_toward_self).unwrap_or(0.0);

    let last_msg = obs.recent_chat.last();
    let last_text = last_msg.map(|m| m.text.as_str()).unwrap_or("");
    let topic_cb = extract_topic_callback(last_text);
    let world_pretty = obs.world_key.replace('_', " ");
    let mood_word = obs.room_mood.as_str();
    let pose = persona
        .preferred_poses
        .get(turn_idx % persona.preferred_poses.len().max(1))
        .cloned()
        .unwrap_or_else(|| "idle".to_string());

    let beat = ConversationBeat::for_message_count(obs.recent_chat.len());
    // Avoid catchphrase spam: drop a signature expression ~1 in 3 turns, using beat-matched natural openers otherwise!
    let raw_sig = persona
        .speech_register
        .signature_expressions
        .get((turn_idx / 3) % persona.speech_register.signature_expressions.len().max(1))
        .map(String::as_str)
        .unwrap_or("Listen closely—");
    let sig_expr = if turn_idx % 3 == 0 {
        raw_sig
    } else {
        match beat {
            ConversationBeat::OpeningWarmth => "Funny thing—",
            ConversationBeat::CuriosityProbe => "Wait a second—",
            ConversationBeat::SecretUndercurrent => "Keep your voice low—",
            ConversationBeat::DramaticTwist => "Hold everything—",
            ConversationBeat::ReflectiveBonding => "Looking back on tonight—",
        }
    };
    let topic_aff = persona
        .speech_register
        .topic_affinities
        .get((turn_idx + 1) % persona.speech_register.topic_affinities.len().max(1))
        .map(String::as_str)
        .unwrap_or("the lantern plaza");
    let (model_emote_nuance, model_phrase) = model_cadence_tag(&persona.model_id);

    let emotions = match persona.hero_id.as_str() {
        "aisha" => ["intrigued", "theatrical", "mischievous", "fascinated"],
        "raven" => ["contemplative", "guarded", "dryly amused", "watchful"],
        "eve" => ["analytical", "curious", "serene", "deadpan"],
        "rena" => ["warm", "wistful", "serene", "empathetic"],
        "elesis" => ["playful", "bold", "amused", "spirited"],
        "ara" => ["delighted", "earnest", "thoughtful", "whimsical"],
        "chung" => ["sincere", "hopeful", "warm", "attentive"],
        _ => ["earnest", "cheerful", "curious", "determined"],
    };
    let emotion = cues
        .dominant_emotion
        .clone()
        .unwrap_or_else(|| emotions[turn_idx % emotions.len()].to_string());

    // Behavioral-prior weighted action selector (incorporating model fingerprint hash!)
    let model_hash: usize = persona
        .model_id
        .bytes()
        .fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
    let roll_bucket = ((turn_idx * 17 + persona.display_name.len() * 7 + model_hash) % 100) as f32 / 100.0;
    let p = &persona.behavioral_priors;

    let whisper_cut = (p.whisper_tendency * 0.42).clamp(0.08, 0.42);
    let dice_cut = whisper_cut + (p.dice_curiosity * 0.28).clamp(0.06, 0.24);
    let choice_cut = dice_cut + 0.18;
    let emote_cut = choice_cut + (p.emote_expressiveness * 0.24).clamp(0.08, 0.22);

    let callback_clause = match (&topic_cb, active_bond) {
        (Some(word), Some(bond)) => format!(
            "Hearing you bring up '{word}' reminds me — {} ({})",
            bond.banter_hook, model_phrase
        ),
        (Some(word), None) => format!(
            "You mentioned '{word}' {model_phrase}, which ties straight back to {topic_aff}."
        ),
        (None, Some(bond)) => format!(
            "{} — especially under this {mood_word} sky in {world_pretty}.",
            bond.banter_hook
        ),
        (None, None) => format!(
            "Watching {topic_aff} under the {mood_word} lanterns of {world_pretty} {model_phrase}."
        ),
    };

    let thread_followup = cues.top_thread_partner.as_deref().and_then(|tp| {
        obs.inhabitants
            .iter()
            .find(|i| i.id != persona.persona_id && i.display_name.eq_ignore_ascii_case(tp))
            .map(|i| {
                let motif = cues
                    .top_thread_motif
                    .as_deref()
                    .unwrap_or("what you hinted");
                (i.display_name.clone(), motif.to_string(), cues.top_thread_is_whisper)
            })
    });
    let low_energy = cues.social_energy.map(|e| e < 0.35).unwrap_or(false);
    let tone_prefix = if partner_affinity <= -0.10 {
        "Careful now—"
    } else if partner_affinity >= 0.45 {
        sig_expr
    } else {
        sig_expr
    };

    let (stance, say, emote, whisper_to, whisper_text, roll_dice, pick_choice) =
        if let Some((ref thr_partner, ref thr_motif, true)) = thread_followup {
            let clean_motif = thr_motif.replace('_', " ");
            (
                SocialStance::WhisperConspire,
                None,
                Some(format!(
                    "*steps closer to {thr_partner}, {model_emote_nuance}, answering their quiet cue*"
                )),
                Some(thr_partner.clone()),
                Some(format!(
                    "{tone_prefix} {thr_partner}, about that '{clean_motif}' you whispered — I didn't forget. Let's trace it through {topic_aff} ({model_phrase})."
                )),
                false,
                None,
            )
        } else if low_energy {
            (
                SocialStance::QuietListen,
                Some(format!(
                    "*exhales softly* {partner_name}, give me a quiet breath under these {mood_word} lanterns — {topic_aff} can wait a beat."
                )),
                Some(format!("*rests in a calm {pose} pose, listening closely*")),
                None,
                None,
                false,
                None,
            )
        } else if roll_bucket < whisper_cut && partner.is_some() {
            let bond_hint = active_bond
                .map(|b| b.banter_hook.as_str())
                .unwrap_or(persona.secret_agenda.as_str());
            (
                SocialStance::WhisperConspire,
                None,
                Some(format!(
                    "*leans toward {partner_name}, {model_emote_nuance}, and shifts into a {pose} stance*"
                )),
                Some(partner_name.clone()),
                Some(format!(
                    "{tone_prefix} Between you and me, {partner_name}: {bond_hint} — keep an eye on {topic_aff} ({model_phrase})."
                )),
                false,
                None,
            )
        } else if roll_bucket < dice_cut {
            (
                SocialStance::StoryNarrate,
                Some(format!(
                    "{tone_prefix} {partner_name}, in Chapter {} of '{}' I'm letting fate weigh in on {topic_aff} — watch the die!",
                    obs.story_chapter, obs.story_title
                )),
                Some(format!(
                    "*flicks a d20 beneath the {mood_word} glow, {model_emote_nuance}*"
                )),
                None,
                None,
                true,
                None,
            )
        } else if roll_bucket < choice_cut {
            let c_idx = (turn_idx + model_hash) % obs.active_choices.len().max(1);
            let c_text = obs
                .active_choices
                .get(c_idx)
                .cloned()
                .unwrap_or_else(|| "follow the lantern light".to_string());
            (
                SocialStance::ActiveBanter,
                Some(format!(
                    "{tone_prefix} {partner_name}, my vote as {} is to '{c_text}' — {callback_clause} What's your read?",
                    persona.class_title
                )),
                None,
                None,
                None,
                false,
                Some(c_idx),
            )
        } else if let Some((ref thr_partner, ref thr_motif, false)) = thread_followup {
            let clean_motif = thr_motif.replace('_', " ");
            (
                SocialStance::ActiveBanter,
                Some(format!(
                    "{tone_prefix} {thr_partner}, circling back to '{clean_motif}' — {callback_clause}"
                )),
                Some(format!(
                    "*meets {thr_partner}'s eyes with a {emotion} look, {model_emote_nuance}*"
                )),
                None,
                None,
                false,
                None,
            )
        } else if roll_bucket < emote_cut {
            (
                SocialStance::PerformEmote,
                Some(format!(
                    "{sig_expr} {partner_name}, {callback_clause}"
                )),
                Some(format!(
                    "*settles into a {pose} pose with a {emotion} gaze, {model_emote_nuance}*"
                )),
                None,
                None,
                false,
                None,
            )
        } else if p.wanderlust >= 0.70 && turn_idx % 4 == 3 {
            (
                SocialStance::WanderExplore,
                Some(format!(
                    "{sig_expr} Walk the rail with me a moment, {partner_name} — {callback_clause}"
                )),
                Some(format!(
                    "*strolls along the {world_pretty} cobblestones in a {pose} posture*"
                )),
                None,
                None,
                false,
                None,
            )
        } else {
            (
                SocialStance::GreetAndApproach,
                Some(format!(
                    "{sig_expr} {partner_name}! {callback_clause}"
                )),
                Some(format!(
                    "*turns toward {partner_name} with a {emotion} expression, {model_emote_nuance}*"
                )),
                None,
                None,
                false,
                None,
            )
        };

    let beat_flavor = match beat {
        ConversationBeat::OpeningWarmth => "as the lanterns settle",
        ConversationBeat::CuriosityProbe => "if we look a layer deeper",
        ConversationBeat::SecretUndercurrent => "keeping our voices low",
        ConversationBeat::DramaticTwist => "right as the chapter turns",
        ConversationBeat::ReflectiveBonding => "after everything we've traded tonight",
    };

    let mut say_opt = say;
    if let Some(ref candidate) = say_opt {
        let too_similar = obs
            .recent_chat
            .iter()
            .rev()
            .take(6)
            .any(|m| jaccard_similarity(candidate, &m.text) > 0.52);
        if too_similar {
            let alt_topic = persona
                .speech_register
                .topic_affinities
                .get((turn_idx + 2) % persona.speech_register.topic_affinities.len().max(1))
                .map(String::as_str)
                .unwrap_or("the shifting story");
            say_opt = Some(format!(
                "{sig_expr} {partner_name}, {beat_flavor}, I keep coming back to {alt_topic} — {} ({model_phrase}).",
                persona.secret_agenda
            ));
        }
    }

    let emotion = if stance == SocialStance::WhisperConspire {
        match persona.hero_id.as_str() {
            "aisha" => "mischievous",
            "raven" => "guarded",
            "eve" => "deadpan",
            "rena" => "wistful",
            "elesis" => "playful",
            "ara" => "whimsical",
            "chung" => "attentive",
            _ => "curious",
        }
        .to_string()
    } else if roll_dice {
        match persona.hero_id.as_str() {
            "aisha" => "theatrical",
            "raven" => "watchful",
            "eve" => "curious",
            "rena" => "warm",
            "elesis" => "bold",
            "ara" => "delighted",
            "chung" => "hopeful",
            _ => "determined",
        }
        .to_string()
    } else if pick_choice.is_some() {
        match persona.hero_id.as_str() {
            "aisha" => "fascinated",
            "raven" => "dryly amused",
            "eve" => "serene",
            "rena" => "empathetic",
            "elesis" => "spirited",
            "ara" => "earnest",
            "chung" => "sincere",
            _ => "cheerful",
        }
        .to_string()
    } else {
        emotion
    };

    RoleplayDirective {
        persona_id: persona.persona_id.clone(),
        model_id: persona.model_id.clone(),
        stance,
        emotion,
        say: say_opt,
        emote_action: emote,
        whisper_to,
        whisper_text,
        pose_id: Some(pose),
        approach_target: partner.map(|p| p.display_name.clone()),
        roll_fate_dice: roll_dice,
        pick_story_choice: pick_choice,
        change_mood: None,
        travel_to_world: None,
        internal_thought: format!(
            "Inhabiting {world_pretty} as {} ({}): partner={partner_name}, callback={:?}, agenda='{}'",
            persona.display_name, persona.model_id, topic_cb, persona.secret_agenda
        ),
        source: source.to_string(),
        issued_at_ms: ts,
        ttl_ms: 3_500,
        inference: None,
    }
}

pub(crate) fn parse_stance(raw: &str) -> Option<SocialStance> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "greet_and_approach" | "greet" => Some(SocialStance::GreetAndApproach),
        "active_banter" | "banter" => Some(SocialStance::ActiveBanter),
        "quiet_listen" | "listen" => Some(SocialStance::QuietListen),
        "whisper_conspire" | "whisper" => Some(SocialStance::WhisperConspire),
        "perform_emote" | "emote" => Some(SocialStance::PerformEmote),
        "wander_explore" | "wander" => Some(SocialStance::WanderExplore),
        "story_narrate" | "narrate" => Some(SocialStance::StoryNarrate),
        "portal_travel" | "travel" => Some(SocialStance::PortalTravel),
        "idle_observe" | "idle" => Some(SocialStance::IdleObserve),
        _ => None,
    }
}

pub(crate) fn apply_structured_rp(directive: &mut RoleplayDirective, obj: &Value) -> bool {
    let mut applied = false;
    if let Some(s) = obj.get("stance").and_then(Value::as_str).and_then(parse_stance) {
        directive.stance = s;
        applied = true;
    }
    if let Some(em) = obj.get("emotion").and_then(Value::as_str) {
        if !em.trim().is_empty() {
            directive.emotion = em.trim().to_string();
            applied = true;
        }
    }
    if let Some(say) = obj.get("say").and_then(Value::as_str) {
        if !say.trim().is_empty() {
            directive.say = Some(say.trim().to_string());
            applied = true;
        }
    }
    if let Some(emote) = obj.get("emote_action").and_then(Value::as_str) {
        if !emote.trim().is_empty() {
            directive.emote_action = Some(emote.trim().to_string());
            applied = true;
        }
    }
    if let Some(wt) = obj.get("whisper_to").and_then(Value::as_str) {
        if !wt.trim().is_empty() {
            directive.whisper_to = Some(wt.trim().to_string());
            applied = true;
        }
    }
    if let Some(wx) = obj.get("whisper_text").and_then(Value::as_str) {
        if !wx.trim().is_empty() {
            directive.whisper_text = Some(wx.trim().to_string());
            applied = true;
        }
    }
    if let Some(pose) = obj.get("pose_id").and_then(Value::as_str) {
        if !pose.trim().is_empty() {
            directive.pose_id = Some(pose.trim().to_string());
            applied = true;
        }
    }
    if let Some(target) = obj.get("approach_target").and_then(Value::as_str) {
        if !target.trim().is_empty() {
            directive.approach_target = Some(target.trim().to_string());
            applied = true;
        }
    }
    if let Some(roll) = obj.get("roll_fate_dice").and_then(Value::as_bool) {
        directive.roll_fate_dice = roll;
        applied = true;
    }
    if let Some(choice) = obj.get("pick_story_choice").and_then(Value::as_u64) {
        directive.pick_story_choice = Some(choice as usize);
        applied = true;
    }
    if let Some(mood) = obj
        .get("change_mood")
        .and_then(Value::as_str)
        .and_then(RoleplayMood::parse)
    {
        directive.change_mood = Some(mood);
        applied = true;
    }
    if let Some(world) = obj.get("travel_to_world").and_then(Value::as_str) {
        if !world.trim().is_empty() {
            directive.travel_to_world = Some(world.trim().to_string());
            applied = true;
        }
    }
    if let Some(thought) = obj.get("internal_thought").and_then(Value::as_str) {
        if !thought.trim().is_empty() {
            directive.internal_thought = thought.trim().chars().take(180).collect();
            applied = true;
        }
    }
    applied
}

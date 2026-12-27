// [LAYER: INFRASTRUCTURE]
//! Multi-Persona Living Elrios World & Roleplay Story Room Sandbox backed directly by
//! `elsword-client-core`'s 2.5D LineMap rail physics (Zero PvP, Zero Dungeon Combat).
//!
//! Supports multiple inhabiting AI personas running different LLM models simultaneously in the
//! same village or story room, tracking 2.5D positions, poses, public chat, `/me` emotes,
//! `/w` whispers, d20 fate rolls, branching story choices, pairwise affinity/trust graphs,
//! per-model emergence fingerprints, and full SHA-256 Rewind state snapshotting/restoration.

use crate::domain::action_types::ElswordSocialDispatch;
use crate::domain::errors::PlayerError;
use crate::domain::interfaces::ILivingWorldEnv;
use crate::domain::observation_types::{
    HudElementObservation, InhabitantObservation, WorldObservation,
};
use crate::domain::persona_types::{
    AgentPersona, ChatChannelKind, ChatMessageRecord, EmergenceReport, RelationshipEdge,
};
use crate::infrastructure::living_world_analytics::{
    assemble_emergence_report, seed_pairwise_bonds_for_newcomer,
};
use crate::plumbing::crc32::now_ms;
use crate::plumbing::emergence_math::{
    classify_relationship_label, compute_relationship_delta, compute_utterance_novelty,
};
use crate::plumbing::roleplay_catalog::{
    evaluate_story_dice_roll, RoleplayMood, StoryTemplate,
};
use crate::plumbing::world_atlas::{
    adjacent_worlds, evaluate_edge_portal_proximity, PortalDirection,
};
use elsword_client_core::client_session::{
    ClientSession, LineSegmentInput, PlayerInput, PlayerPose,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

struct InhabitantSlot {
    persona: AgentPersona,
    session: ClientSession,
    pose: PlayerPose,
    last_bubble_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedInhabitant {
    persona: AgentPersona,
    pos: [f32; 3],
    is_right: bool,
    last_bubble_text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LivingWorldRewindBlob {
    tick: u64,
    world_key: String,
    room_mood: RoleplayMood,
    story_chapter: u32,
    chat_seq: u64,
    chat_log: Vec<ChatMessageRecord>,
    inhabitants: Vec<PersistedInhabitant>,
    relationships: BTreeMap<String, RelationshipEdge>,
    notable_moments: Vec<String>,
}

pub struct LivingWorldSandboxEnv {
    session_id: String,
    world_id: i32,
    world_key: String,
    segments: Vec<LineSegmentInput>,
    stage_min_x: f32,
    stage_max_x: f32,
    story: StoryTemplate,
    room_mood: RoleplayMood,
    story_chapter: u32,
    tick: u64,
    chat_seq: u64,
    inhabitants: BTreeMap<String, InhabitantSlot>,
    chat_log: Vec<ChatMessageRecord>,
    relationships: BTreeMap<String, RelationshipEdge>,
    notable_moments: Vec<String>,
    active_modal: Option<String>,
    human_input_detected: bool,
}

impl LivingWorldSandboxEnv {
    pub fn new(
        session_id: impl Into<String>,
        story: StoryTemplate,
        segments: Vec<LineSegmentInput>,
    ) -> Self {
        let (min_x, max_x) = compute_stage_bounds(&segments);
        let world_key = story.world_slug.clone();
        let room_mood = story.mood;
        Self {
            session_id: session_id.into(),
            world_id: 20001,
            world_key,
            segments,
            stage_min_x: min_x,
            stage_max_x: max_x,
            story,
            room_mood,
            story_chapter: 1,
            tick: 0,
            chat_seq: 0,
            inhabitants: BTreeMap::new(),
            chat_log: Vec::new(),
            relationships: BTreeMap::new(),
            notable_moments: Vec::new(),
            active_modal: None,
            human_input_detected: false,
        }
    }

    pub fn set_human_input_detected(&mut self, detected: bool) {
        self.human_input_detected = detected;
    }

    pub fn set_active_modal(&mut self, modal: Option<String>) {
        self.active_modal = modal;
    }

    pub fn inject_human_chat(&mut self, human_name: &str, text: &str) {
        let recent_texts = self.recent_utterance_texts(16);
        let novelty = compute_utterance_novelty(text, &recent_texts);
        self.push_chat(
            ChatChannelKind::PublicTown,
            "human_player",
            human_name,
            "human",
            None,
            text.to_string(),
            "engaged".to_string(),
            novelty,
        );
    }

    pub fn build_social_hud(&self) -> Vec<HudElementObservation> {
        vec![
            HudElementObservation {
                id: "btn-roleplay-room".to_string(),
                som_id: 1,
                role: "button".to_string(),
                label: "Roleplay & Story Rooms (T)".to_string(),
                bounds: [1060, 24, 170, 38],
                enabled: true,
                focused: false,
                visible: true,
            },
            HudElementObservation {
                id: "btn-poses".to_string(),
                som_id: 2,
                role: "button".to_string(),
                label: "Poses & Emotes".to_string(),
                bounds: [900, 24, 145, 38],
                enabled: true,
                focused: false,
                visible: true,
            },
            HudElementObservation {
                id: "btn-companions".to_string(),
                som_id: 3,
                role: "button".to_string(),
                label: "Pets & Mounts (U)".to_string(),
                bounds: [740, 24, 145, 38],
                enabled: true,
                focused: false,
                visible: true,
            },
            HudElementObservation {
                id: "btn-world-map".to_string(),
                som_id: 4,
                role: "button".to_string(),
                label: "Elrios World Map (N)".to_string(),
                bounds: [580, 24, 145, 38],
                enabled: true,
                focused: false,
                visible: true,
            },
            HudElementObservation {
                id: "inp-chat".to_string(),
                som_id: 5,
                role: "textbox".to_string(),
                label: "World Chat Input".to_string(),
                bounds: [24, 660, 360, 36],
                enabled: true,
                focused: false,
                visible: true,
            },
        ]
    }

    fn recent_utterance_texts(&self, limit: usize) -> Vec<String> {
        self.chat_log
            .iter()
            .rev()
            .take(limit)
            .map(|m| m.text.clone())
            .collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn push_chat(
        &mut self,
        channel: ChatChannelKind,
        speaker_id: &str,
        speaker_name: &str,
        speaker_model: &str,
        recipient_name: Option<String>,
        text: String,
        emotion: String,
        novelty_score: f32,
    ) {
        self.chat_seq = self.chat_seq.saturating_add(1);
        self.chat_log.push(ChatMessageRecord {
            seq: self.chat_seq,
            tick: self.tick,
            timestamp_ms: now_ms(),
            channel,
            speaker_id: speaker_id.to_string(),
            speaker_name: speaker_name.to_string(),
            speaker_model: speaker_model.to_string(),
            recipient_name,
            text,
            emotion,
            novelty_score,
        });
        if self.chat_log.len() > 256 {
            let excess = self.chat_log.len() - 256;
            self.chat_log.drain(0..excess);
        }
    }

    fn bump_relationship(
        &mut self,
        from_name: &str,
        to_name: &str,
        affinity_delta: f32,
        trust_delta: f32,
        note: &str,
    ) {
        if from_name.eq_ignore_ascii_case(to_name) {
            return;
        }
        let key = format!("{from_name}->{to_name}");
        let edge = self
            .relationships
            .entry(key)
            .or_insert_with(|| RelationshipEdge {
                from_persona: from_name.to_string(),
                to_persona: to_name.to_string(),
                affinity: 0.1,
                trust: 0.25,
                interactions: 0,
                relationship_label: "Curious Stranger".to_string(),
                last_note: String::new(),
            });
        edge.affinity = (edge.affinity + affinity_delta).clamp(-1.0, 1.0);
        edge.trust = (edge.trust + trust_delta).clamp(0.0, 1.0);
        edge.interactions = edge.interactions.saturating_add(1);
        edge.relationship_label =
            classify_relationship_label(edge.affinity, edge.trust, edge.interactions).to_string();
        edge.last_note = note.chars().take(96).collect();
    }

    fn push_notable_moment(&mut self, moment: String) {
        self.notable_moments.push(moment);
        if self.notable_moments.len() > 128 {
            let excess = self.notable_moments.len() - 128;
            self.notable_moments.drain(0..excess);
        }
    }
}

impl ILivingWorldEnv for LivingWorldSandboxEnv {
    fn list_personas(&self) -> Vec<AgentPersona> {
        self.inhabitants
            .values()
            .map(|slot| slot.persona.clone())
            .collect()
    }

    fn spawn_persona(&mut self, persona: AgentPersona, spawn_x: f32) -> Result<(), PlayerError> {
        let clamped_x = spawn_x.clamp(self.stage_min_x + 80.0, self.stage_max_x - 80.0);
        let mut session = ClientSession::new();
        let pose = session.load_linemap(self.world_id, &self.segments, [clamped_x, 0.0, 0.0]);
        let existing: Vec<&AgentPersona> = self.inhabitants.values().map(|s| &s.persona).collect();
        seed_pairwise_bonds_for_newcomer(&persona, &existing, &mut self.relationships);
        let id = persona.persona_id.clone();
        self.inhabitants.insert(
            id,
            InhabitantSlot {
                persona,
                session,
                pose,
                last_bubble_text: None,
            },
        );
        Ok(())
    }

    fn observe_as(&self, persona_id: &str) -> Result<WorldObservation, PlayerError> {
        let slot = self.inhabitants.get(persona_id).ok_or_else(|| {
            PlayerError::PersonaNotFound(format!("Persona '{persona_id}' not in world"))
        })?;

        let mut inhabitants = Vec::with_capacity(self.inhabitants.len());
        for other in self.inhabitants.values() {
            let rel_key = format!(
                "{}->{}",
                other.persona.display_name, slot.persona.display_name
            );
            let affinity = self
                .relationships
                .get(&rel_key)
                .map(|e| e.affinity)
                .unwrap_or(0.1);
            inhabitants.push(InhabitantObservation {
                id: other.persona.persona_id.clone(),
                display_name: other.persona.display_name.clone(),
                hero_id: other.persona.hero_id.clone(),
                class_title: other.persona.class_title.clone(),
                model_id: other.persona.model_id.clone(),
                is_human: false,
                is_npc: false,
                pos: other.pose.pos,
                is_right: other.pose.is_right,
                active_pose: other.persona.active_pose.clone(),
                emotion: other.persona.current_emotion.clone(),
                last_bubble_text: other.last_bubble_text.clone(),
                affinity_toward_self: affinity,
            });
        }

        let nearby_portal_target =
            evaluate_edge_portal_proximity(slot.pose.pos[0], self.stage_min_x, self.stage_max_x)
                .and_then(|(dir, _)| {
                    let (west, east) = adjacent_worlds(&self.world_key);
                    match dir {
                        PortalDirection::West => west.map(ToString::to_string),
                        PortalDirection::East => east.map(ToString::to_string),
                    }
                });

        let recent_chat: Vec<ChatMessageRecord> = self
            .chat_log
            .iter()
            .filter(|m| {
                // Private whispers are ONLY visible to sender & recipient!
                m.channel != ChatChannelKind::PrivateWhisper
                    || m.speaker_id == slot.persona.persona_id
                    || m.recipient_name
                        .as_deref()
                        .map(|r| r.eq_ignore_ascii_case(&slot.persona.display_name))
                        .unwrap_or(false)
            })
            .rev()
            .take(16)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();

        Ok(WorldObservation {
            tick: self.tick,
            timestamp_ms: now_ms(),
            session_id: self.session_id.clone(),
            persona_id: slot.persona.persona_id.clone(),
            display_name: slot.persona.display_name.clone(),
            hero_id: slot.persona.hero_id.clone(),
            model_id: slot.persona.model_id.clone(),
            world_key: self.world_key.clone(),
            story_title: self.story.title.clone(),
            story_scenario: self.story.scenario.clone(),
            story_theme: self.story.theme,
            room_mood: self.room_mood,
            story_chapter: self.story_chapter,
            active_choices: self.story.choices.clone(),
            viewport_width: 1280,
            viewport_height: 720,
            pose: slot.pose.clone(),
            active_pose_id: slot.persona.active_pose.clone(),
            current_emotion: slot.persona.current_emotion.clone(),
            inhabitants,
            recent_chat,
            hud_elements: self.build_social_hud(),
            active_modal: self.active_modal.clone(),
            human_input_detected: self.human_input_detected,
            stage_min_x: self.stage_min_x,
            stage_max_x: self.stage_max_x,
            nearby_portal_target,
            screenshot_data_url: None,
        })
    }

    fn step_persona(
        &mut self,
        persona_id: &str,
        input: &PlayerInput,
        social: &ElswordSocialDispatch,
        emotion: &str,
    ) -> Result<WorldObservation, PlayerError> {
        // Strictly peaceful 2.5D locomotion — strip any combat fields at the physics boundary!
        let peaceful_input = PlayerInput {
            move_x: input.move_x.clamp(-1, 1),
            sprint: input.sprint,
            jump: input.jump,
            dt: input.dt.clamp(1.0 / 120.0, 0.05),
            drop_down: input.drop_down,
            attack_z: false,
            attack_x: false,
            skill_slot: 0,
            awake: false,
            refill_mp: false,
            mp_delta: 0.0,
            root_motion_dx: 0.0,
        };

        let (speaker_name, speaker_model, speaker_pos) = {
            let slot = self.inhabitants.get_mut(persona_id).ok_or_else(|| {
                PlayerError::PersonaNotFound(format!("Persona '{persona_id}' not found"))
            })?;
            let next_pose = slot.session.step_player(&peaceful_input).ok_or_else(|| {
                PlayerError::Environment("elsword-client-core step_player returned None".into())
            })?;
            slot.pose = next_pose;
            if let Some(ref p) = social.pose_id {
                slot.persona.active_pose = p.clone();
            }
            if !emotion.trim().is_empty() {
                slot.persona.current_emotion = emotion.trim().to_string();
            }
            (
                slot.persona.display_name.clone(),
                slot.persona.model_id.clone(),
                slot.pose.pos,
            )
        };

        self.tick = self.tick.saturating_add(1);

        // Apply social actions: public chat, emotes, whispers, d20 dice, story choices, mood, world travel
        let recent_texts = self.recent_utterance_texts(20);

        if let Some(ref emote) = social.emote_action {
            let clean = emote.trim();
            if !clean.is_empty() {
                let nov = compute_utterance_novelty(clean, &recent_texts);
                self.push_chat(
                    ChatChannelKind::EmoteAction,
                    persona_id,
                    &speaker_name,
                    &speaker_model,
                    None,
                    clean.to_string(),
                    emotion.to_string(),
                    nov,
                );
                if let Some(slot) = self.inhabitants.get_mut(persona_id) {
                    slot.last_bubble_text = Some(clean.to_string());
                }
            }
        }

        if let Some(ref line) = social.chat_line {
            let clean = line.trim();
            if !clean.is_empty() {
                let nov = compute_utterance_novelty(clean, &recent_texts);
                self.push_chat(
                    ChatChannelKind::RoleplayRoom,
                    persona_id,
                    &speaker_name,
                    &speaker_model,
                    None,
                    clean.to_string(),
                    emotion.to_string(),
                    nov,
                );
                if let Some(slot) = self.inhabitants.get_mut(persona_id) {
                    slot.last_bubble_text = Some(clean.to_string());
                }
                // Warm affinity with nearby listeners
                let nearby_names: Vec<String> = self
                    .inhabitants
                    .values()
                    .filter(|o| {
                        o.persona.persona_id != persona_id
                            && (o.pose.pos[0] - speaker_pos[0]).abs() <= 550.0
                    })
                    .map(|o| o.persona.display_name.clone())
                    .collect();
                for other_name in nearby_names {
                    let (aff_d, trust_d) = compute_relationship_delta(emotion, nov, false, clean);
                    self.bump_relationship(&speaker_name, &other_name, aff_d, trust_d, clean);
                }
            }
        }

        if let (Some(ref target), Some(ref wtext)) = (&social.whisper_to, &social.whisper_text) {
            let clean = wtext.trim();
            if !clean.is_empty() {
                let nov = compute_utterance_novelty(clean, &recent_texts);
                self.push_chat(
                    ChatChannelKind::PrivateWhisper,
                    persona_id,
                    &speaker_name,
                    &speaker_model,
                    Some(target.clone()),
                    clean.to_string(),
                    emotion.to_string(),
                    nov,
                );
                let (aff_d, trust_d) = compute_relationship_delta(emotion, nov, true, clean);
                self.bump_relationship(&speaker_name, target, aff_d, trust_d, clean);
                // Being entrusted with a private whisper immediately shifts the listener's impression too!
                self.bump_relationship(
                    target,
                    &speaker_name,
                    aff_d * 0.65,
                    trust_d * 0.75,
                    &format!("Received private whisper: {clean}"),
                );
                self.push_notable_moment(format!(
                    "tick {}: {} ({}) whispered privately to {}",
                    self.tick, speaker_name, speaker_model, target
                ));
            }
        }

        if social.roll_fate_dice {
            let seed = self
                .tick
                .wrapping_mul(31)
                .wrapping_add(self.chat_seq.wrapping_mul(17));
            let roll = evaluate_story_dice_roll(&speaker_name, 20, seed);
            self.push_chat(
                ChatChannelKind::FateDice,
                persona_id,
                &speaker_name,
                &speaker_model,
                None,
                roll.narration.clone(),
                emotion.to_string(),
                0.95,
            );
            self.push_notable_moment(format!(
                "tick {}: {} rolled d20={} ({})",
                self.tick, speaker_name, roll.roll, roll.label
            ));
        }

        if let Some(choice_idx) = social.pick_story_choice {
            if let Some(choice_label) = self.story.choices.get(choice_idx).cloned() {
                self.story_chapter = self.story_chapter.saturating_add(1);
                let text = format!(
                    "chose Chapter {} branch: \"{}\"",
                    self.story_chapter, choice_label
                );
                self.push_chat(
                    ChatChannelKind::StoryChoice,
                    persona_id,
                    &speaker_name,
                    &speaker_model,
                    None,
                    text,
                    emotion.to_string(),
                    0.92,
                );
                self.push_notable_moment(format!(
                    "tick {}: {} advanced to Chapter {} ({})",
                    self.tick, speaker_name, self.story_chapter, choice_label
                ));
            }
        }

        if let Some(mood) = social.change_mood {
            if mood != self.room_mood {
                self.room_mood = mood;
                self.push_notable_moment(format!(
                    "tick {}: {} shifted room lighting mood to {}",
                    self.tick,
                    speaker_name,
                    mood.as_str()
                ));
            }
        }

        if let Some(ref dest_world) = social.travel_world_slug {
            if dest_world != &self.world_key {
                self.world_key = dest_world.clone();
                self.push_notable_moment(format!(
                    "tick {}: {} led the group across Elrios to {}",
                    self.tick, speaker_name, dest_world
                ));
            }
        }

        self.observe_as(persona_id)
    }

    fn build_emergence_report(&self) -> EmergenceReport {
        let personas: Vec<&AgentPersona> = self.inhabitants.values().map(|s| &s.persona).collect();
        assemble_emergence_report(
            &self.session_id,
            &self.world_key,
            &self.story.title,
            self.room_mood.as_str(),
            &personas,
            &self.chat_log,
            &self.relationships,
            &self.notable_moments,
        )
    }

    fn snapshot_state_bytes(&self) -> Result<Vec<u8>, PlayerError> {
        let inhabitants = self
            .inhabitants
            .values()
            .map(|s| PersistedInhabitant {
                persona: s.persona.clone(),
                pos: s.pose.pos,
                is_right: s.pose.is_right,
                last_bubble_text: s.last_bubble_text.clone(),
            })
            .collect();
        let blob = LivingWorldRewindBlob {
            tick: self.tick,
            world_key: self.world_key.clone(),
            room_mood: self.room_mood,
            story_chapter: self.story_chapter,
            chat_seq: self.chat_seq,
            chat_log: self.chat_log.clone(),
            inhabitants,
            relationships: self.relationships.clone(),
            notable_moments: self.notable_moments.clone(),
        };
        serde_json::to_vec(&blob)
            .map_err(|e| PlayerError::Environment(format!("world snapshot encode failed: {e}")))
    }

    fn restore_state_bytes(&mut self, bytes: &[u8]) -> Result<(), PlayerError> {
        let blob: LivingWorldRewindBlob = serde_json::from_slice(bytes)
            .map_err(|e| PlayerError::Environment(format!("world snapshot decode failed: {e}")))?;
        self.tick = blob.tick;
        self.world_key = blob.world_key;
        self.room_mood = blob.room_mood;
        self.story_chapter = blob.story_chapter;
        self.chat_seq = blob.chat_seq;
        self.chat_log = blob.chat_log;
        self.relationships = blob.relationships;
        self.notable_moments = blob.notable_moments;
        self.inhabitants.clear();
        for p in blob.inhabitants {
            let mut session = ClientSession::new();
            let mut pose = session.load_linemap(self.world_id, &self.segments, p.pos);
            pose.is_right = p.is_right;
            let id = p.persona.persona_id.clone();
            self.inhabitants.insert(
                id,
                InhabitantSlot {
                    persona: p.persona,
                    session,
                    pose,
                    last_bubble_text: p.last_bubble_text,
                },
            );
        }
        Ok(())
    }
}

fn compute_stage_bounds(segments: &[LineSegmentInput]) -> (f32, f32) {
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    for s in segments {
        min_x = min_x.min(s.start[0]).min(s.end[0]);
        max_x = max_x.max(s.start[0]).max(s.end[0]);
    }
    if min_x.is_finite() && max_x.is_finite() {
        (min_x + 40.0, max_x - 40.0)
    } else {
        (-1200.0, 1200.0)
    }
}

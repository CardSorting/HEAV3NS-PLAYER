// [LAYER: CORE]
//! Sub-millisecond 60 Hz Peaceful Social Locomotion & Roleplay Action Controller (0% I/O, 0 `.unwrap()`).
//!
//! Strictly peaceful: NEVER emits `attack_z`, `attack_x`, `skill_slot`, or `awake`.
//! Enforces:
//!   1. Instant `0 ms` Human Override yield (`obs.human_input_detected`).
//!   2. 5-Stop `RoleplayPosture` gating (`ObserveOnly`, `WhisperDraft`, `EmoteAndWander`, `RoleplayActive`, `WorldAutonomous`).
//!   3. Natural personal-space 2.5D rail locomotion (`125..245 cm` conversation spacing, turning to face speakers).
//!   4. Exactly-once chat/emote/whisper/dice/story-choice dispatch per `RoleplayDirective.issued_at_ms`.

use crate::domain::action_types::{ElswordSocialDispatch, PlayerActionFrame};
use crate::domain::harness_types::{RoleplayDirective, RoleplayPosture, SocialStance};
use crate::domain::observation_types::WorldObservation;
use crate::plumbing::rp_room_policy::ZoneContainmentPolicy;
use crate::plumbing::social_rail_math::{
    desired_facing_dir, is_facing_partner, signed_rail_distance, vertical_delta,
};
use elsword_client_core::client_session::PlayerInput;
use std::collections::BTreeMap;
use std::time::Instant;

#[derive(Debug, Default)]
pub struct SocialReflexController {
    wander_dirs: BTreeMap<String, i8>,
    last_dispatched_directive: BTreeMap<String, (u64, u32)>,
}

fn directive_dispatch_fingerprint(d: &RoleplayDirective) -> u32 {
    let payload = format!(
        "{:?}|{}|{}|{}|{}|{:?}",
        d.stance,
        d.say.as_deref().unwrap_or(""),
        d.whisper_text.as_deref().unwrap_or(""),
        d.emote_action.as_deref().unwrap_or(""),
        d.roll_fate_dice,
        d.pick_story_choice,
    );
    crate::plumbing::crc32::crc32_ieee(payload.as_bytes())
}

impl SocialReflexController {
    pub fn new() -> Self {
        Self::default()
    }

    /// Standard 60 Hz peaceful reflex decision using default balanced personal space (`180 cm`).
    pub fn decide(
        &mut self,
        obs: &WorldObservation,
        directive: &RoleplayDirective,
        posture: RoleplayPosture,
        dt: f32,
    ) -> PlayerActionFrame {
        self.decide_with_priors(obs, directive, posture, dt, 180.0, 0.45)
    }

    /// Persona-calibrated 60 Hz peaceful reflex decision using default town-observatory movement.
    pub fn decide_with_priors(
        &mut self,
        obs: &WorldObservation,
        directive: &RoleplayDirective,
        posture: RoleplayPosture,
        dt: f32,
        personal_space_cm: f32,
        wanderlust: f32,
    ) -> PlayerActionFrame {
        self.decide_in_zone(
            obs,
            directive,
            posture,
            dt,
            personal_space_cm,
            wanderlust,
            ZoneContainmentPolicy::PeacefulTownObservatory,
        )
    }

    /// Zone-contained 60 Hz peaceful reflex decision.
    /// Under `ZoneContainmentPolicy::RpRoomSlotOnly`, strips ALL town movement, portal travel,
    /// and wandering so the persona stays strictly seated inside its RP Room cast slot (`0..=3`)
    /// while performing full in-character chat, emotes, whispers, poses, d20 dice, and story choices.
    #[allow(clippy::too_many_arguments)]
    pub fn decide_in_zone(
        &mut self,
        obs: &WorldObservation,
        directive: &RoleplayDirective,
        posture: RoleplayPosture,
        dt: f32,
        personal_space_cm: f32,
        wanderlust: f32,
        zone_policy: ZoneContainmentPolicy,
    ) -> PlayerActionFrame {
        let started = Instant::now();
        let mut input = PlayerInput {
            dt: dt.clamp(1.0 / 120.0, 0.05),
            ..PlayerInput::default()
        };

        // 1. Instant Human Override — NEVER fight the player's hands!
        if obs.human_input_detected {
            return build_frame(
                obs,
                input,
                ElswordSocialDispatch::default(),
                directive.stance,
                &directive.emotion,
                posture,
                "human_override_yield",
                true,
                started,
            );
        }

        // 2. ObserveOnly / WhisperDraft — zero live movement or chat dispatch
        if !posture.allows_movement() {
            return build_frame(
                obs,
                input,
                ElswordSocialDispatch::default(),
                SocialStance::IdleObserve,
                &directive.emotion,
                posture,
                "posture_observe_or_draft",
                false,
                started,
            );
        }

        if obs.active_modal.is_some() {
            return build_frame(
                obs,
                input,
                ElswordSocialDispatch::default(),
                SocialStance::IdleObserve,
                &directive.emotion,
                posture,
                "modal_open_hold_movement",
                false,
                started,
            );
        }

        // 3. Determine natural peaceful locomotion — or enforce strict RP-Room-Slot-Only seating!
        let reason: String;
        let effective_stance: SocialStance;
        if zone_policy.is_rp_room_only() {
            effective_stance = match directive.stance {
                SocialStance::PortalTravel | SocialStance::WanderExplore => {
                    SocialStance::ActiveBanter
                }
                other => other,
            };
            reason = "rp_room_slot_seated".to_string();
        } else {
            effective_stance = directive.stance;
            let comfort_min = (personal_space_cm - 35.0).clamp(85.0, 220.0);
            let comfort_max = (personal_space_cm + 55.0).clamp(comfort_min + 60.0, 330.0);
            let target_partner = directive
                .approach_target
                .as_deref()
                .and_then(|name| obs.find_inhabitant(name))
                .or_else(|| obs.nearest_inhabitant());

            match directive.stance {
                SocialStance::WanderExplore | SocialStance::PortalTravel => {
                    let dir = self
                        .wander_dirs
                        .entry(obs.persona_id.clone())
                        .or_insert(1);
                    if obs.pose.pos[0] >= obs.stage_max_x - 160.0 {
                        *dir = -1;
                    } else if obs.pose.pos[0] <= obs.stage_min_x + 160.0 {
                        *dir = 1;
                    }
                    input.move_x = *dir;
                    input.sprint =
                        directive.stance == SocialStance::PortalTravel || wanderlust >= 0.80;
                    reason = if directive.stance == SocialStance::PortalTravel {
                        "portal_travel_stride".to_string()
                    } else {
                        "town_wander_explore".to_string()
                    };
                }
                SocialStance::IdleObserve | SocialStance::QuietListen => {
                    if let Some(p) = target_partner {
                        let sd = signed_rail_distance(obs.pose.pos, p.pos, obs.pose.tangent);
                        let abs_d = sd.abs();
                        let dir = desired_facing_dir(sd, 20.0);
                        if abs_d < comfort_min - 10.0 {
                            input.move_x = -dir;
                            reason = "respect_personal_space".to_string();
                        } else if !is_facing_partner(obs.pose.is_right, sd) {
                            input.move_x = dir;
                            reason = "turn_to_listen".to_string();
                        } else if wanderlust >= 0.65
                            && abs_d > comfort_max + 80.0
                            && (obs.tick % 24) < 6
                        {
                            let wdir = self.wander_dirs.entry(obs.persona_id.clone()).or_insert(1);
                            if obs.pose.pos[0] >= obs.stage_max_x - 180.0 {
                                *wdir = -1;
                            } else if obs.pose.pos[0] <= obs.stage_min_x + 180.0 {
                                *wdir = 1;
                            }
                            input.move_x = *wdir;
                            reason = "scenic_wanderlust_stroll".to_string();
                        } else {
                            reason = "attentive_listening".to_string();
                        }
                    } else if wanderlust >= 0.60 && (obs.tick % 20) < 6 {
                        let wdir = self.wander_dirs.entry(obs.persona_id.clone()).or_insert(1);
                        if obs.pose.pos[0] >= obs.stage_max_x - 180.0 {
                            *wdir = -1;
                        } else if obs.pose.pos[0] <= obs.stage_min_x + 180.0 {
                            *wdir = 1;
                        }
                        input.move_x = *wdir;
                        reason = "scenic_wanderlust_stroll".to_string();
                    } else {
                        reason = "quiet_town_idle".to_string();
                    }
                }
                _ => {
                    if let Some(p) = target_partner {
                        let sd = signed_rail_distance(obs.pose.pos, p.pos, obs.pose.tangent);
                        let abs_d = sd.abs();
                        let dy = vertical_delta(obs.pose.pos, p.pos);
                        let dir = desired_facing_dir(sd, 18.0);
                        let effective_max = if directive.stance == SocialStance::WhisperConspire {
                            (comfort_max - 30.0).max(comfort_min + 25.0)
                        } else {
                            comfort_max
                        };
                        if dy > 110.0 && obs.pose.on_ground {
                            input.move_x = dir;
                            input.jump = true;
                            reason = "hop_to_partner_tier".to_string();
                        } else if abs_d > effective_max {
                            input.move_x = dir;
                            input.sprint = abs_d > 420.0;
                            reason = "approach_conversation_circle".to_string();
                        } else if abs_d < comfort_min {
                            input.move_x = -dir;
                            reason = "respect_personal_space".to_string();
                        } else if !is_facing_partner(obs.pose.is_right, sd) {
                            input.move_x = dir;
                            reason = "face_conversation_partner".to_string();
                        } else if dy.abs() <= 140.0 {
                            reason = "in_social_conversation_circle".to_string();
                        } else {
                            reason = "social_presence_hold".to_string();
                        }
                    } else {
                        reason = "solo_town_presence".to_string();
                    }
                }
            }
        }

        // 4. Attach expressive social actions ONCE per distinct directive (zero 60 Hz spam AND safe
        // against two distinct directives issued within the same wall-clock millisecond!)
        let mut social = ElswordSocialDispatch::from_locomotion(&input);
        let fp = directive_dispatch_fingerprint(directive);
        let already_fired = self
            .last_dispatched_directive
            .get(&obs.persona_id)
            .copied()
            == Some((directive.issued_at_ms, fp))
            && directive.issued_at_ms > 0;

        if !already_fired && directive.issued_at_ms > 0 {
            self.last_dispatched_directive
                .insert(obs.persona_id.clone(), (directive.issued_at_ms, fp));

            social.pose_id = directive.pose_id.clone();
            social.emote_action = directive.emote_action.clone();

            if posture.allows_chat() {
                social.chat_line = directive.say.clone();
                social.whisper_to = directive.whisper_to.clone();
                social.whisper_text = directive.whisper_text.clone();
                social.roll_fate_dice = directive.roll_fate_dice;
                social.pick_story_choice = directive.pick_story_choice;
                social.change_mood = directive.change_mood;
            }
            if posture.allows_world_travel() && !zone_policy.is_rp_room_only() {
                social.travel_world_slug = directive.travel_to_world.clone();
            }
        }

        build_frame(
            obs,
            input,
            social,
            effective_stance,
            &directive.emotion,
            posture,
            &reason,
            false,
            started,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn build_frame(
    obs: &WorldObservation,
    input: PlayerInput,
    social: ElswordSocialDispatch,
    stance: SocialStance,
    emotion: &str,
    posture: RoleplayPosture,
    reason: &str,
    human_yielded: bool,
    started: Instant,
) -> PlayerActionFrame {
    PlayerActionFrame {
        tick: obs.tick,
        persona_id: obs.persona_id.clone(),
        display_name: obs.display_name.clone(),
        model_id: obs.model_id.clone(),
        input,
        social,
        stance,
        emotion: emotion.to_string(),
        posture,
        reflex_reason: reason.to_string(),
        human_yielded,
        reflex_latency_us: started.elapsed().as_micros() as u64,
        wal_seq: None,
    }
}

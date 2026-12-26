// [LAYER: CORE]
//! 4-Scout Parallel Social Context Legion (`HEAV3NS-MICRO` Parallel Read / Fenced Write methodology, 0% I/O).
//!
//! Concurrently evaluates 4 read-only social & narrative scouts before a persona speaks:
//!   1. `SocialProximityScout`   — Who is nearby, personal space, affinity, and isolated newcomers
//!   2. `ConversationToneScout`  — Recent chat rhythm, whispers, silence gaps, and novelty pressure
//!   3. `NarrativeArcScout`      — Story chapter, unpicked branching choices, and d20 fate momentum
//!   4. `WorldAtmosphereScout`   — Room lighting mood (`twilight`/`midnight`/`rainy`/`hearthfire`/`arcane`),
//!                                 pose expressiveness, and Elrios portal proximity

use crate::domain::harness_types::SocialStance;
use crate::domain::native_types::{SocialLegionBrief, SocialScoutInsight};
use crate::domain::observation_types::WorldObservation;
use crate::domain::persona_types::ChatChannelKind;
use crate::plumbing::affect_and_rhythm::ConversationBeat;
use crate::plumbing::roleplay_catalog::RoleplayMood;
use crate::plumbing::rp_room_policy::ZoneContainmentPolicy;
use crate::plumbing::social_rail_math::{signed_rail_distance, SOCIAL_CONVERSATION_MAX_CM};
use std::time::Instant;

/// Runs all 4 read-only social scouts under the default `RpRoomSlotOnly` containment policy.
pub fn consult_social_legion(obs: &WorldObservation) -> SocialLegionBrief {
    consult_social_legion_in_zone(obs, ZoneContainmentPolicy::RpRoomSlotOnly)
}

/// Runs all 4 read-only social scouts aware of both `ConversationBeat` and `ZoneContainmentPolicy`.
pub fn consult_social_legion_in_zone(
    obs: &WorldObservation,
    zone_policy: ZoneContainmentPolicy,
) -> SocialLegionBrief {
    let started = Instant::now();

    let prox_scout = scout_social_proximity(obs, zone_policy);
    let tone_scout = scout_conversation_tone(obs);
    let arc_scout = scout_narrative_arc(obs);
    let atmo_scout = scout_world_atmosphere(obs, zone_policy);

    let insights = vec![prox_scout, tone_scout, arc_scout, atmo_scout];

    let best = insights
        .iter()
        .max_by(|a, b| a.confidence.total_cmp(&b.confidence));
    let fused_stance = best
        .map(|b| b.recommended_stance)
        .unwrap_or(SocialStance::ActiveBanter);
    let suggested_partner = insights
        .iter()
        .filter_map(|i| i.suggested_partner.as_ref().map(|p| (p.clone(), i.confidence)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(p, _)| p);
    let suggested_pose = insights
        .iter()
        .filter_map(|i| i.suggested_pose.as_ref().map(|p| (p.clone(), i.confidence)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(p, _)| p);

    let fused_summary = format!(
        "world={} mood={} stance={:?} partner={:?} pose={:?} | scouts=[{}]",
        obs.world_key,
        obs.room_mood.as_str(),
        fused_stance,
        suggested_partner,
        suggested_pose,
        insights
            .iter()
            .map(|i| format!("{}:{:?}({:.2})", i.scout_name, i.recommended_stance, i.confidence))
            .collect::<Vec<_>>()
            .join("; ")
    );

    SocialLegionBrief {
        persona_id: obs.persona_id.clone(),
        display_name: obs.display_name.clone(),
        world_key: obs.world_key.clone(),
        room_mood: obs.room_mood.as_str().to_string(),
        fused_stance,
        suggested_partner,
        suggested_pose,
        specialist_insights: insights,
        fused_summary,
        elapsed_us: started.elapsed().as_micros() as u64,
    }
}

fn scout_social_proximity(
    obs: &WorldObservation,
    zone_policy: ZoneContainmentPolicy,
) -> SocialScoutInsight {
    let Some(nearest) = obs.nearest_inhabitant() else {
        return SocialScoutInsight {
            scout_name: "SocialProximityScout".to_string(),
            recommended_stance: if zone_policy.is_rp_room_only() {
                SocialStance::PerformEmote
            } else {
                SocialStance::WanderExplore
            },
            confidence: 0.72,
            suggested_partner: None,
            suggested_pose: Some("stargaze".to_string()),
            rationale: if zone_policy.is_rp_room_only() {
                "Seated solo in RP room slot — hold pose and invite newcomers".to_string()
            } else {
                "Solo in town — wander plaza and explore scenery".to_string()
            },
        };
    };

    let dist = signed_rail_distance(obs.pose.pos, nearest.pos, obs.pose.tangent).abs();
    if dist > SOCIAL_CONVERSATION_MAX_CM + 40.0 {
        SocialScoutInsight {
            scout_name: "SocialProximityScout".to_string(),
            recommended_stance: SocialStance::GreetAndApproach,
            confidence: 0.84,
            suggested_partner: Some(nearest.display_name.clone()),
            suggested_pose: Some("wave".to_string()),
            rationale: format!(
                "{} is {:.0}cm away -> walk over and greet warmly",
                nearest.display_name, dist
            ),
        }
    } else if nearest.affinity_toward_self >= 0.35 {
        SocialScoutInsight {
            scout_name: "SocialProximityScout".to_string(),
            recommended_stance: SocialStance::WhisperConspire,
            confidence: 0.78,
            suggested_partner: Some(nearest.display_name.clone()),
            suggested_pose: Some("tea_sip".to_string()),
            rationale: format!(
                "Close trust with {} (affinity={:.2}) -> prime for private whisper or inside joke",
                nearest.display_name, nearest.affinity_toward_self
            ),
        }
    } else {
        SocialScoutInsight {
            scout_name: "SocialProximityScout".to_string(),
            recommended_stance: SocialStance::ActiveBanter,
            confidence: 0.75,
            suggested_partner: Some(nearest.display_name.clone()),
            suggested_pose: Some("idle".to_string()),
            rationale: format!(
                "Standing in conversation circle with {} ({:.0}cm)",
                nearest.display_name, dist
            ),
        }
    }
}

fn scout_conversation_tone(obs: &WorldObservation) -> SocialScoutInsight {
    let Some(last) = obs.recent_chat.last() else {
        return SocialScoutInsight {
            scout_name: "ConversationToneScout".to_string(),
            recommended_stance: SocialStance::GreetAndApproach,
            confidence: 0.86,
            suggested_partner: obs.nearest_inhabitant().map(|p| p.display_name.clone()),
            suggested_pose: Some("wave".to_string()),
            rationale: "Quiet plaza — break the ice with an in-character opening".to_string(),
        };
    };

    if last.speaker_id == obs.persona_id {
        SocialScoutInsight {
            scout_name: "ConversationToneScout".to_string(),
            recommended_stance: SocialStance::QuietListen,
            confidence: 0.66,
            suggested_partner: obs.nearest_inhabitant().map(|p| p.display_name.clone()),
            suggested_pose: Some("sit_emote".to_string()),
            rationale: "Spoke most recently — leave breathing room or react with a quiet emote".to_string(),
        }
    } else if last.channel == ChatChannelKind::PrivateWhisper {
        SocialScoutInsight {
            scout_name: "ConversationToneScout".to_string(),
            recommended_stance: SocialStance::WhisperConspire,
            confidence: 0.90,
            suggested_partner: Some(last.speaker_name.clone()),
            suggested_pose: Some("class_stance".to_string()),
            rationale: format!(
                "Received private whisper from {} -> reply confidentially or react subtly",
                last.speaker_name
            ),
        }
    } else {
        SocialScoutInsight {
            scout_name: "ConversationToneScout".to_string(),
            recommended_stance: SocialStance::ActiveBanter,
            confidence: 0.82,
            suggested_partner: Some(last.speaker_name.clone()),
            suggested_pose: Some("laugh".to_string()),
            rationale: format!(
                "Build naturally on {}'s line (novelty={:.2}, emotion={})",
                last.speaker_name, last.novelty_score, last.emotion
            ),
        }
    }
}

fn scout_narrative_arc(obs: &WorldObservation) -> SocialScoutInsight {
    let beat = ConversationBeat::for_message_count(obs.recent_chat.len());
    let has_dice_recently = obs
        .recent_chat
        .iter()
        .rev()
        .take(4)
        .any(|m| m.channel == ChatChannelKind::FateDice);
    if matches!(beat, ConversationBeat::DramaticTwist)
        || (!obs.active_choices.is_empty() && !has_dice_recently && obs.recent_chat.len() >= 3)
    {
        SocialScoutInsight {
            scout_name: "NarrativeArcScout".to_string(),
            recommended_stance: SocialStance::StoryNarrate,
            confidence: 0.80,
            suggested_partner: None,
            suggested_pose: Some("class_stance".to_string()),
            rationale: format!(
                "Beat '{}' in Chapter {} of '{}' is ripe for a branching choice or d20 fate roll",
                beat.as_str(),
                obs.story_chapter,
                obs.story_title
            ),
        }
    } else if matches!(beat, ConversationBeat::SecretUndercurrent) {
        SocialScoutInsight {
            scout_name: "NarrativeArcScout".to_string(),
            recommended_stance: SocialStance::WhisperConspire,
            confidence: 0.77,
            suggested_partner: obs.nearest_inhabitant().map(|p| p.display_name.clone()),
            suggested_pose: Some("tea_sip".to_string()),
            rationale: format!(
                "Beat '{}' invites a quiet confidence or subplot hint in '{}'",
                beat.as_str(),
                obs.story_title
            ),
        }
    } else {
        SocialScoutInsight {
            scout_name: "NarrativeArcScout".to_string(),
            recommended_stance: SocialStance::ActiveBanter,
            confidence: 0.64,
            suggested_partner: None,
            suggested_pose: None,
            rationale: format!(
                "Beat '{}' — develop character chemistry in '{}'",
                beat.as_str(),
                obs.story_title
            ),
        }
    }
}

fn scout_world_atmosphere(
    obs: &WorldObservation,
    zone_policy: ZoneContainmentPolicy,
) -> SocialScoutInsight {
    if !zone_policy.is_rp_room_only() {
        if let Some(ref portal) = obs.nearby_portal_target {
            return SocialScoutInsight {
                scout_name: "WorldAtmosphereScout".to_string(),
                recommended_stance: SocialStance::PortalTravel,
                confidence: 0.64,
                suggested_partner: None,
                suggested_pose: Some("wave".to_string()),
                rationale: format!("Standing near Elrios portal toward '{portal}'"),
            };
        }
    }
    let mood_pose = match obs.room_mood {
        RoleplayMood::Hearthfire => "tea_sip",
        RoleplayMood::Rainy => "sit_emote",
        RoleplayMood::Midnight | RoleplayMood::Arcane => "stargaze",
        RoleplayMood::Twilight => "wave",
    };
    SocialScoutInsight {
        scout_name: "WorldAtmosphereScout".to_string(),
        recommended_stance: SocialStance::PerformEmote,
        confidence: 0.68,
        suggested_partner: None,
        suggested_pose: Some(mood_pose.to_string()),
        rationale: format!(
            "Room atmosphere is '{}' -> pose '{}' fits scene lighting",
            obs.room_mood.as_str(),
            mood_pose
        ),
    }
}

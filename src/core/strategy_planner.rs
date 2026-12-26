// [LAYER: CORE]
//! Per-Persona Deliberative Roleplay Planner bridging:
//!   - 4-Scout Parallel Social Context Legion (`social_legion`)
//!   - Hermetic Per-Character Cognitive Silos (`IPersonaSiloPool`: private `LUMI-MEMORY/1`,
//!     private `GLXB` v2 8-shard archive, private `ToolLoopBreaker`, `PaddedRoom` containment,
//!     model-calibrated context budgets, and `compress_and_stitch_prompt` Pyramid Compression)
//!   - Shared Strictly-Public World Chronicle Blackboard (`IWorldChronicleBlackboard` delta cursors)
//!   - Modal `HEAV3NS-FLOW` (`IFlowRoleplayGateway`) (0% I/O).

use crate::core::social_legion::consult_social_legion;
use crate::domain::errors::PlayerError;
use crate::domain::harness_types::{RoleplayDirective, SocialStance};
use crate::domain::interfaces::{
    IFlowRoleplayGateway, IMicroSpatialSubstrate, IPersonaSiloPool, IWorldChronicleBlackboard,
};
use crate::domain::observation_types::WorldObservation;
use crate::domain::persona_types::AgentPersona;
use crate::plumbing::affect_and_rhythm::{
    render_open_threads_anchor, synthesize_loop_breaker_catalyst, ConversationBeat,
};
use crate::plumbing::crc32::now_ms;
use crate::plumbing::silo_memory_math::compress_roleplay_context;
use std::collections::BTreeMap;
use std::sync::Arc;

pub struct RoleplayStrategyPlanner {
    flow: Arc<dyn IFlowRoleplayGateway>,
    micro: Arc<dyn IMicroSpatialSubstrate>,
    silos: Arc<dyn IPersonaSiloPool>,
    chronicle: Arc<dyn IWorldChronicleBlackboard>,
    min_refresh_interval_ms: u64,
    directives_by_persona: BTreeMap<String, RoleplayDirective>,
    updates_count: u32,
}

impl RoleplayStrategyPlanner {
    pub fn new(
        flow: Arc<dyn IFlowRoleplayGateway>,
        micro: Arc<dyn IMicroSpatialSubstrate>,
        silos: Arc<dyn IPersonaSiloPool>,
        chronicle: Arc<dyn IWorldChronicleBlackboard>,
        min_refresh_interval_ms: u64,
    ) -> Self {
        Self {
            flow,
            micro,
            silos,
            chronicle,
            min_refresh_interval_ms: min_refresh_interval_ms.max(250),
            directives_by_persona: BTreeMap::new(),
            updates_count: 0,
        }
    }

    pub fn current_directive_for(&self, persona_id: &str) -> RoleplayDirective {
        self.directives_by_persona
            .get(persona_id)
            .cloned()
            .unwrap_or_default()
    }

    pub fn latest_directive(&self) -> RoleplayDirective {
        self.directives_by_persona
            .values()
            .max_by_key(|d| d.issued_at_ms)
            .cloned()
            .unwrap_or_default()
    }

    pub fn updates_count(&self) -> u32 {
        self.updates_count
    }

    pub fn hysteresis_fold_count(&self) -> u64 {
        self.silos.total_kv_folds()
    }

    pub fn should_refresh(&self, obs: &WorldObservation, force: bool) -> bool {
        if force {
            return true;
        }
        let Some(cur) = self.directives_by_persona.get(&obs.persona_id) else {
            return true;
        };
        let elapsed = now_ms().saturating_sub(cur.issued_at_ms);
        elapsed >= self.min_refresh_interval_ms.min(cur.ttl_ms) || obs.tick % 90 == 0
    }

    pub fn apply_external_directive(
        &mut self,
        persona: &AgentPersona,
        obs: &WorldObservation,
        directive: RoleplayDirective,
    ) {
        self.silos.record_turn_outcome(persona, obs, &directive);
        self.directives_by_persona
            .insert(directive.persona_id.clone(), directive);
        self.updates_count = self.updates_count.saturating_add(1);
    }

    /// Computes a single persona's next roleplay turn strictly inside its own cognitive silo,
    /// returning `(RoleplayDirective, estimated_prompt_tokens)`.
    #[allow(clippy::too_many_arguments)]
    pub async fn compute_roleplay_turn(
        flow: &dyn IFlowRoleplayGateway,
        micro: &dyn IMicroSpatialSubstrate,
        silos: &dyn IPersonaSiloPool,
        chronicle: &dyn IWorldChronicleBlackboard,
        persona: &AgentPersona,
        obs: &WorldObservation,
        recent_summary: &str,
        phase_anchor: &str,
    ) -> Result<(RoleplayDirective, usize), PlayerError> {
        // 1. Ingest ONLY what this character personally witnessed/heard (TITAN-FIREWALL + redactor!)
        silos.ensure_silo(persona);
        let _ = silos.ingest_observation(persona, obs);

        // 2. Subjective recall from THIS character's private silo + GLXB v2 compressed archive shards
        let recall = silos.recall_for_turn(persona, obs, 6);

        // 3. Enforce 5-Tier Padded Room Containment Ladder (`Quarantined`/`Frozen` -> silent hold!)
        if recall.isolation_tier.blocks_live_speech() {
            return Ok((
                RoleplayDirective {
                    persona_id: persona.persona_id.clone(),
                    model_id: persona.model_id.clone(),
                    stance: SocialStance::IdleObserve,
                    emotion: "quiet".to_string(),
                    say: None,
                    emote_action: None,
                    whisper_to: None,
                    whisper_text: None,
                    pose_id: Some("idle".to_string()),
                    approach_target: None,
                    roll_fate_dice: false,
                    pick_story_choice: None,
                    change_mood: None,
                    travel_to_world: None,
                    internal_thought: format!(
                        "Holding silence under Padded Room {:?} containment.",
                        recall.isolation_tier
                    ),
                    source: format!("padded-room-{}", recall.isolation_tier.as_str()),
                    issued_at_ms: now_ms(),
                    ttl_ms: 2_000,
                    inference: None,
                },
                0,
            ));
        }

        // 4. Read ONLY incremental public World Chronicle Blackboard delta since THIS character's cursor
        let cursor = silos.chronicle_cursor(&persona.persona_id);
        let delta = chronicle.read_delta_since(cursor, 4);
        if delta.current_epoch > cursor {
            silos.advance_chronicle_cursor(&persona.persona_id, delta.current_epoch);
        }

        // 5. 4-Scout Parallel Social Context Legion (< 50 us)
        let legion = consult_social_legion(obs);

        // 6. Pull shared world-level lore from HEAV3NS-FLOW Knowledge Bridge + Affect/Threads + Pyramid Compression
        let kb_ctx = flow.fetch_context_window(&obs.session_id, 1536).await;
        let beat = ConversationBeat::for_message_count(obs.recent_chat.len());
        let affect_anchor = recall.affective_state.render_prompt_anchor();
        let threads_anchor = render_open_threads_anchor(&recall.open_threads);
        let mut combined_raw = format!(
            "{phase_anchor} [BEAT: {}]\n{affect_anchor}\n{recent_summary} | legion:[{}] | silo_kv:[{}] | {}",
            beat.as_str(),
            legion.fused_summary,
            recall.working_kv_context,
            recall.lumi_memory_envelope
        );
        if !threads_anchor.is_empty() {
            combined_raw.push('\n');
            combined_raw.push_str(&threads_anchor);
        }
        if !delta.rendered_anchor.is_empty() {
            combined_raw.push('\n');
            combined_raw.push_str(&delta.rendered_anchor);
        }
        if let Some(ctx) = kb_ctx {
            combined_raw.push_str("\nworld_kb:[");
            combined_raw.push_str(&ctx);
            combined_raw.push(']');
        }
        let model_cap = silos.model_input_token_budget(&persona.persona_id).min(4_096);
        let (combined, _, _) = compress_roleplay_context(
            &combined_raw,
            model_cap,
            Some(format!("silo:{}", persona.persona_id)),
        );
        let est_tokens = (combined.len() / 4).max(16);

        let mut directive = flow.generate_roleplay_turn(persona, obs, &combined).await?;
        if directive.emotion.trim().is_empty() {
            directive.emotion = recall.affective_state.dominant_emotion.clone();
        }
        if directive.pose_id.is_none() {
            directive.pose_id = legion.suggested_pose;
        }
        if directive.approach_target.is_none() {
            directive.approach_target = legion.suggested_partner;
        }

        // 7. Hermetic per-character anti-repetition loop breaker (`G1` — persona-voiced catalyst!)
        let sig = format!(
            "{}:{:?}:{}",
            persona.persona_id,
            directive.stance,
            directive.say.as_deref().unwrap_or("")
        );
        if silos.check_persona_loop_signature(&persona.persona_id, &sig) {
            let sig_expr = persona
                .speech_register
                .signature_expressions
                .first()
                .map(String::as_str)
                .unwrap_or("Wait a moment—");
            let topic_aff = persona
                .speech_register
                .topic_affinities
                .get((obs.tick as usize) % persona.speech_register.topic_affinities.len().max(1))
                .map(String::as_str)
                .unwrap_or("the story ahead");
            directive.stance = SocialStance::StoryNarrate;
            directive.roll_fate_dice = true;
            directive.say = Some(synthesize_loop_breaker_catalyst(
                &persona.display_name,
                sig_expr,
                topic_aff,
                recall.open_threads.first(),
                &obs.world_key,
                obs.tick,
            ));
            directive.internal_thought = format!(
                "{} [silo-loop-breaker injected persona-voiced catalyst]",
                directive.internal_thought
            );
        }

        // 8. Reconcile public-only world emergence summary (never leak whispers/monologues!)
        let fact_key = format!("social:{}:{}", obs.world_key, persona.persona_id);
        let fact_val = format!(
            "model={} emotion={} stance={:?} pose={:?}",
            persona.model_id, directive.emotion, directive.stance, directive.pose_id
        );
        micro.record_memory(&fact_key, &fact_val, "social_emergence");
        let _ = flow
            .reconcile_world_memory(&obs.session_id, &fact_key, &fact_val)
            .await;

        Ok((directive, est_tokens))
    }

    pub async fn refresh(
        &mut self,
        persona: &AgentPersona,
        obs: &WorldObservation,
        recent_summary: &str,
        phase_anchor: &str,
    ) -> Result<(RoleplayDirective, usize), PlayerError> {
        let (directive, est_tokens) = Self::compute_roleplay_turn(
            self.flow.as_ref(),
            self.micro.as_ref(),
            self.silos.as_ref(),
            self.chronicle.as_ref(),
            persona,
            obs,
            recent_summary,
            phase_anchor,
        )
        .await?;
        self.apply_external_directive(persona, obs, directive.clone());
        Ok((directive, est_tokens))
    }
}

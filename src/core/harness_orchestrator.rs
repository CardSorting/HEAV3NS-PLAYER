// [LAYER: CORE]
//! Unified Dual-Loop Roleplay & Emergence `PlayerHarness` Orchestrator uniting:
//!   - 60 Hz Peaceful `SocialReflexController` (`elsword-client-core` 2.5D LineMap town locomotion)
//!   - Multi-Persona, Multi-Model Cohort Registry (ALL 8 `HEAV3NS-CLIENT` heroes!)
//!   - 4-Scout Parallel Social Context Legion (`social_legion`)
//!   - Pencil-First Roleplay Draft Preview (`pencil_preview`, `SessionVfs` dry-run novelty check)
//!   - Modal `HEAV3NS-FLOW` Multi-Model Roleplay Gateway + 4-Breakpoint Hysteresis KV Folding
//!   - Outcome-Verified Social CUA Batch Settlement (`cua_settlement` + `HEAV3NS-FLOW` + `HEAV3NS-MICRO`)
//!   - True SHA-256 Time-Machine Rewind Save & Restore (branchable "what-if" emergence timelines!)
//!   - Binary-Only CRC32 WAL (`HPLR\x01`, `0` plain `.json` on disk) + RLVR Emergence Telemetry

use crate::core::narrative_phase_engine::{CustomNarrativePhaseSpec, NarrativePhaseEngine};
use crate::core::pencil_preview::preview_roleplay_in_pencil;
use crate::core::social_legion::consult_social_legion;
use crate::core::social_reflex::SocialReflexController;
use crate::core::strategy_planner::RoleplayStrategyPlanner;
use crate::domain::action_types::{PlayerActionFrame, SpatialUiReceipt, SpatialUiRequest};
use crate::domain::chronicle_types::{
    SiloDrBackupRecord, SiloDrScrubReport, WorldChronicleEntry,
};
use crate::domain::errors::PlayerError;
use crate::domain::harness_types::{FlowGatewayStatus, RoleplayDirective, RoleplayPosture};
use crate::domain::interfaces::{
    IFlowRoleplayGateway, ILivingWorldEnv, IMicroSpatialSubstrate, INarrativePhaseStore,
    IPersonaSiloPool, IReplayLedger, ITelemetrySink, IWorldChronicleBlackboard,
};
use crate::domain::narrative_phase_types::{
    NarrativeMilestoneStatus, NarrativePhasePlan, NarrativePhaseRollOutcome,
};
use crate::domain::native_types::{
    RewindRestoreResult, RoleplayPencilDraft, RoleplayPencilPreviewReport, SocialLegionBrief,
};
use crate::domain::observation_types::WorldObservation;
use crate::domain::persona_types::AgentPersona;
use crate::domain::replay_types::{
    ReplayTickRecord, RewindCheckpointSummary, WAL_KIND_PENCIL_PREVIEW, WAL_KIND_REWIND,
    WAL_KIND_ROLEPLAY_TURN, WAL_KIND_SOCIAL_LEGION, WAL_KIND_SPATIAL_UI,
};
use crate::domain::silo_types::{
    CharacterMemoryLane, CharacterMemoryRecord, CharacterMemoryTier, ContextPoolQueryHit,
    ContextPoolSweepReport, PersonaContextPoolSummary, PersonaIsolationTier, PersonaSiloSummary,
    SiloConsolidationReport, SiloContainmentStatus, SiloIsolationAuditReport,
};
use crate::personas::blueprint::{PersonaFactoryDescriptor, PersonaSpawnOptions};
use crate::personas::factory::{IPersonaFactory, PersonaFactoryRegistry};
use crate::plumbing::rp_room_policy::{validate_spatial_ui_target, ZoneContainmentPolicy};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Debug, Clone, Default)]
pub struct HarnessCounters {
    pub ticks_processed: u64,
    pub public_messages_emitted: u32,
    pub whispers_emitted: u32,
    pub emotes_emitted: u32,
    pub dice_rolls_emitted: u32,
    pub human_yields: u32,
    pub spatial_ui_ops: u32,
    pub rewind_checkpoints: u32,
    pub rewind_restores: u32,
    pub pencil_previews: u32,
    pub legion_consults: u32,
    pub latencies_us: Vec<u64>,
}

pub struct PlayerHarness {
    posture: RoleplayPosture,
    zone_policy: ZoneContainmentPolicy,
    human_override_latched: bool,
    persona_registry: PersonaFactoryRegistry,
    personas: BTreeMap<String, AgentPersona>,
    default_model: String,
    reflex: SocialReflexController,
    planner: RoleplayStrategyPlanner,
    pub(crate) narrative_phases: NarrativePhaseEngine,
    flow: Arc<dyn IFlowRoleplayGateway>,
    micro: Arc<dyn IMicroSpatialSubstrate>,
    pub(crate) silos: Arc<dyn IPersonaSiloPool>,
    pub(crate) chronicle: Arc<dyn IWorldChronicleBlackboard>,
    pub(crate) ledger: Arc<dyn IReplayLedger>,
    pub(crate) telemetry: Arc<dyn ITelemetrySink>,
    pub(crate) counters: HarnessCounters,
    last_observation: Option<WorldObservation>,
}

impl PlayerHarness {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        posture: RoleplayPosture,
        default_model: String,
        flow: Arc<dyn IFlowRoleplayGateway>,
        micro: Arc<dyn IMicroSpatialSubstrate>,
        silos: Arc<dyn IPersonaSiloPool>,
        chronicle: Arc<dyn IWorldChronicleBlackboard>,
        phase_store: Option<Arc<dyn INarrativePhaseStore>>,
        ledger: Arc<dyn IReplayLedger>,
        telemetry: Arc<dyn ITelemetrySink>,
        roleplay_interval_ms: u64,
    ) -> Self {
        let planner = RoleplayStrategyPlanner::new(
            Arc::clone(&flow),
            Arc::clone(&micro),
            Arc::clone(&silos),
            Arc::clone(&chronicle),
            roleplay_interval_ms,
        );
        Self {
            posture,
            zone_policy: ZoneContainmentPolicy::RpRoomSlotOnly,
            human_override_latched: false,
            persona_registry: PersonaFactoryRegistry::with_builtin_heroes(),
            personas: BTreeMap::new(),
            default_model,
            reflex: SocialReflexController::new(),
            planner,
            narrative_phases: NarrativePhaseEngine::load_or_default(
                phase_store,
                "default-session",
                "Living Elrios Chronicle",
            ),
            flow,
            micro,
            silos,
            chronicle,
            ledger,
            telemetry,
            counters: HarnessCounters::default(),
            last_observation: None,
        }
    }

    pub fn register_persona(&mut self, persona: AgentPersona) {
        self.silos.ensure_silo(&persona);
        self.personas.insert(persona.persona_id.clone(), persona);
    }

    /// Dynamically registers a new `IPersonaFactory` (e.g., custom OC or experiment persona) at runtime.
    pub fn register_persona_factory(&mut self, factory: Box<dyn IPersonaFactory>) {
        self.persona_registry.register(factory);
    }

    /// Instantiates a persona from the active `PersonaFactoryRegistry` with spawn-time overrides
    /// and registers the resulting `AgentPersona` + its hermetic cognitive silo in this harness.
    pub fn spawn_from_factory(
        &mut self,
        factory_query: &str,
        options: &PersonaSpawnOptions,
    ) -> Result<AgentPersona, PlayerError> {
        let bp = self
            .persona_registry
            .create(factory_query, &self.default_model, options)
            .ok_or_else(|| {
                PlayerError::PersonaNotFound(format!("Persona factory '{factory_query}' not found"))
            })?;
        let persona = AgentPersona::from(bp);
        self.silos.ensure_silo(&persona);
        self.personas
            .insert(persona.persona_id.clone(), persona.clone());
        Ok(persona)
    }

    pub fn list_character_silos(&self) -> Vec<PersonaSiloSummary> {
        self.silos.list_silos()
    }

    pub fn inspect_character_silo(
        &self,
        persona_id: &str,
    ) -> Result<(PersonaSiloSummary, Vec<CharacterMemoryRecord>), PlayerError> {
        self.silos.inspect_silo(persona_id)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn write_character_memory(
        &self,
        persona_id: &str,
        tier: CharacterMemoryTier,
        lane: CharacterMemoryLane,
        key: &str,
        content: &str,
        subject_persona: Option<&str>,
        world_key: &str,
        tick: u64,
        salience: f32,
    ) -> Result<CharacterMemoryRecord, PlayerError> {
        self.silos.write_memory(
            persona_id,
            tier,
            lane,
            key,
            content,
            subject_persona,
            world_key,
            tick,
            salience,
        )
    }

    pub fn consolidate_character_silo(
        &self,
        persona_id: &str,
        current_tick: u64,
    ) -> Result<SiloConsolidationReport, PlayerError> {
        self.silos.consolidate_silo(persona_id, current_tick)
    }

    pub fn verify_silo_isolation(&self) -> SiloIsolationAuditReport {
        self.silos.verify_all_silos()
    }

    pub fn query_character_context_pool(
        &self,
        persona_id: &str,
        query: &str,
        limit: usize,
    ) -> Result<Vec<ContextPoolQueryHit>, PlayerError> {
        self.silos.query_context_pool(persona_id, query, limit)
    }

    pub fn character_context_pool_summary(
        &self,
        persona_id: &str,
    ) -> Result<PersonaContextPoolSummary, PlayerError> {
        self.silos.context_pool_summary(persona_id)
    }

    pub fn sweep_character_context_pool(
        &self,
        persona_id: &str,
        max_age_ms: u64,
        max_batches: usize,
        max_bytes: usize,
    ) -> Result<ContextPoolSweepReport, PlayerError> {
        self.silos
            .sweep_context_pool(persona_id, max_age_ms, max_batches, max_bytes)
    }

    pub fn quarantine_character_silo(
        &self,
        persona_id: &str,
        min_tier: PersonaIsolationTier,
        reason: &str,
    ) -> Result<SiloContainmentStatus, PlayerError> {
        self.silos.quarantine_silo(persona_id, min_tier, reason)
    }

    pub fn release_character_silo_quarantine(
        &self,
        persona_id: &str,
        operator_note: &str,
    ) -> Result<SiloContainmentStatus, PlayerError> {
        self.silos
            .release_silo_quarantine(persona_id, operator_note)
    }

    pub fn character_containment_status(
        &self,
        persona_id: &str,
    ) -> Result<SiloContainmentStatus, PlayerError> {
        self.silos.containment_status(persona_id)
    }

    pub fn narrative_phase_plan(&self) -> NarrativePhasePlan {
        self.narrative_phases.plan().clone()
    }

    pub fn active_phase_anchor(&self) -> String {
        self.narrative_phases.active_phase_anchor()
    }

    pub fn plan_custom_narrative_phases(
        &mut self,
        session_id: &str,
        story_title: &str,
        specs: Vec<CustomNarrativePhaseSpec>,
        auto_roll_enabled: bool,
    ) -> Result<NarrativePhasePlan, PlayerError> {
        self.narrative_phases
            .replace_plan(session_id, story_title, specs, auto_roll_enabled)
    }

    pub fn update_narrative_milestone(
        &mut self,
        phase_id: &str,
        milestone_id: &str,
        status: NarrativeMilestoneStatus,
        owner_persona_id: Option<&str>,
        evidence: Option<&str>,
    ) -> Result<(), PlayerError> {
        self.narrative_phases.update_milestone(
            phase_id,
            milestone_id,
            status,
            owner_persona_id,
            evidence,
        )
    }

    pub fn verify_and_roll_narrative_phase(
        &mut self,
        gate_passed: bool,
        evidence_note: &str,
        tick: u64,
    ) -> NarrativePhaseRollOutcome {
        let persona_ids: Vec<String> = self.personas.keys().cloned().collect();
        self.narrative_phases.verify_and_roll_active_phase(
            gate_passed,
            evidence_note,
            self.silos.as_ref(),
            &persona_ids,
            tick,
        )
    }

    pub fn post_chronicle_event(
        &self,
        author_persona_id: &str,
        world_key: &str,
        category: &str,
        title: &str,
        summary: &str,
    ) -> Result<WorldChronicleEntry, PlayerError> {
        self.chronicle
            .post_public_event(author_persona_id, world_key, category, title, summary)
    }

    pub fn list_chronicle_entries(&self) -> Vec<WorldChronicleEntry> {
        self.chronicle.list_entries()
    }

    pub fn chronicle_epoch(&self) -> u64 {
        self.chronicle.current_epoch()
    }

    pub fn create_silo_dr_backup(&self, label: &str) -> Result<SiloDrBackupRecord, PlayerError> {
        self.silos.create_dr_backup(label)
    }

    pub fn scrub_silo_dr_backups(&self) -> Result<SiloDrScrubReport, PlayerError> {
        self.silos.scrub_dr_backups()
    }

    pub fn recover_silo_dr_backup(&self) -> Result<(SiloDrBackupRecord, usize), PlayerError> {
        self.silos.recover_latest_dr_backup()
    }

    pub fn list_persona_factories(&self) -> Vec<PersonaFactoryDescriptor> {
        self.persona_registry.list_descriptors(&self.default_model)
    }

    pub fn resolve_persona(&self, persona_id: &str, hero_hint: &str) -> AgentPersona {
        if let Some(p) = self.personas.get(persona_id) {
            return p.clone();
        }
        let mut p = self
            .persona_registry
            .create(hero_hint, &self.default_model, &PersonaSpawnOptions::default())
            .map(AgentPersona::from)
            .unwrap_or_else(|| {
                AgentPersona::from(crate::personas::create_persona_blueprint(
                    hero_hint,
                    &self.default_model,
                    &PersonaSpawnOptions::default(),
                ))
            });
        if !persona_id.trim().is_empty() {
            p.persona_id = persona_id.to_string();
        }
        p
    }

    pub fn list_personas(&self) -> Vec<AgentPersona> {
        self.personas.values().cloned().collect()
    }

    pub fn posture(&self) -> RoleplayPosture {
        self.posture
    }

    pub fn set_posture(&mut self, posture: RoleplayPosture) {
        self.posture = posture;
    }

    pub fn zone_policy(&self) -> ZoneContainmentPolicy {
        self.zone_policy
    }

    pub fn set_zone_policy(&mut self, policy: ZoneContainmentPolicy) {
        self.zone_policy = policy;
    }

    pub fn is_human_override_latched(&self) -> bool {
        self.human_override_latched
    }

    pub fn set_human_override(&mut self, active: bool) {
        self.human_override_latched = active;
    }

    pub fn current_directive(&self) -> RoleplayDirective {
        self.planner.latest_directive()
    }

    pub fn hysteresis_fold_count(&self) -> u64 {
        self.planner.hysteresis_fold_count()
    }

    pub fn should_refresh_roleplay(&self, obs: &WorldObservation, force: bool) -> bool {
        let effective_human = self.human_override_latched || obs.human_input_detected;
        !effective_human && self.planner.should_refresh(obs, force)
    }

    pub fn recent_summary_for(&self, obs: &WorldObservation) -> String {
        format!(
            "ticks={} msgs={} whispers={} emotes={} world={}",
            self.counters.ticks_processed,
            self.counters.public_messages_emitted,
            self.counters.whispers_emitted,
            self.counters.emotes_emitted,
            obs.world_key
        )
    }

    pub fn counters(&self) -> &HarnessCounters {
        &self.counters
    }

    pub fn last_observation(&self) -> Option<&WorldObservation> {
        self.last_observation.as_ref()
    }

    pub fn list_rewind_checkpoints(&self) -> Vec<RewindCheckpointSummary> {
        self.micro.list_rewind_checkpoints()
    }

    pub fn consult_social_legion(
        &mut self,
        obs: &WorldObservation,
    ) -> Result<SocialLegionBrief, PlayerError> {
        let brief = consult_social_legion(obs);
        let _ = self
            .ledger
            .append_event(WAL_KIND_SOCIAL_LEGION, brief.fused_summary.as_bytes())?;
        self.counters.legion_consults = self.counters.legion_consults.saturating_add(1);
        Ok(brief)
    }

    pub fn preview_roleplay_draft(
        &mut self,
        persona: &AgentPersona,
        world_key: &str,
        draft: &RoleplayPencilDraft,
        recent_utterances: &[String],
        dt: f32,
    ) -> Result<RoleplayPencilPreviewReport, PlayerError> {
        let report =
            preview_roleplay_in_pencil(persona, world_key, draft, recent_utterances, dt)?;
        let rec = format!(
            "rp-pencil|persona={}|world={}|nov={:.2}|safe={}|sha={}",
            report.persona_id,
            report.world_key,
            report.lexical_novelty,
            report.safe_to_speak,
            &report.preview_sha256[..12]
        );
        let _ = self
            .ledger
            .append_event(WAL_KIND_PENCIL_PREVIEW, rec.as_bytes())?;
        self.counters.pencil_previews = self.counters.pencil_previews.saturating_add(1);
        Ok(report)
    }

    pub fn save_rewind_checkpoint(
        &mut self,
        obs: &WorldObservation,
        label: &str,
        env_state_bytes: Vec<u8>,
    ) -> Result<RewindCheckpointSummary, PlayerError> {
        // Bundle BOTH living world state AND all character cognitive silos into one SHA-256 CAS blob
        // so rewinding a timeline prevents any "future memory bleed" across alternate branches!
        let silos_bytes = self.silos.snapshot_all_silos_bytes().unwrap_or_default();
        let mut bundle = Vec::with_capacity(8 + env_state_bytes.len() + silos_bytes.len());
        bundle.extend_from_slice(b"RWND");
        bundle.extend_from_slice(&(env_state_bytes.len() as u32).to_le_bytes());
        bundle.extend_from_slice(&env_state_bytes);
        bundle.extend_from_slice(&silos_bytes);

        let snap = self.micro.save_rewind_checkpoint(obs, label, bundle);
        let meta = format!(
            "rewind:save:{}:{}:{}:{}",
            snap.snapshot_id, obs.tick, label, snap.state_sha256
        );
        let _ = self.ledger.append_event(WAL_KIND_REWIND, meta.as_bytes())?;
        self.counters.rewind_checkpoints = self.counters.rewind_checkpoints.saturating_add(1);
        Ok(snap)
    }

    pub fn restore_rewind_checkpoint(
        &mut self,
        snapshot_id: &str,
        env: Option<&mut dyn ILivingWorldEnv>,
    ) -> Result<RewindRestoreResult, PlayerError> {
        let (res, blob) = self.micro.restore_rewind_checkpoint(snapshot_id)?;
        let (env_slice, silos_slice) = if blob.len() >= 8 && &blob[0..4] == b"RWND" {
            let env_len = u32::from_le_bytes([blob[4], blob[5], blob[6], blob[7]]) as usize;
            let split = 8usize.saturating_add(env_len).min(blob.len());
            (&blob[8..split], &blob[split..])
        } else {
            (blob.as_slice(), &[][..])
        };

        if let Some(world) = env {
            if !env_slice.is_empty() {
                world.restore_state_bytes(env_slice)?;
            }
        }
        if !silos_slice.is_empty() {
            let _ = self.silos.restore_all_silos_bytes(silos_slice)?;
        }
        let meta = format!(
            "rewind:restore:{}:frame={}:sha={}",
            res.snapshot_id, res.restored_frame_index, res.state_sha256
        );
        let _ = self.ledger.append_event(WAL_KIND_REWIND, meta.as_bytes())?;
        self.counters.rewind_restores = self.counters.rewind_restores.saturating_add(1);
        Ok(res)
    }

    pub fn apply_external_directive(
        &mut self,
        persona: &AgentPersona,
        obs: &WorldObservation,
        directive: RoleplayDirective,
    ) -> Result<(), PlayerError> {
        let rec = format!(
            "rp-turn|persona={}|model={}|stance={:?}|emotion={}|src={}",
            directive.persona_id,
            directive.model_id,
            directive.stance,
            directive.emotion,
            directive.source
        );
        let _ = self
            .ledger
            .append_event(WAL_KIND_ROLEPLAY_TURN, rec.as_bytes())?;
        self.planner.apply_external_directive(persona, obs, directive);
        Ok(())
    }

    /// Fast 60 Hz peaceful reflex tick (< 0.2 ms) — used directly when Modal `HEAV3NS-FLOW`
    /// runs asynchronously in the background so HTTPS RTT never stalls live town movement.
    pub fn process_observation_reflex_only(
        &mut self,
        obs: &WorldObservation,
        dt: f32,
    ) -> Result<PlayerActionFrame, PlayerError> {
        self.micro.sync_hud(
            obs.viewport_width,
            obs.viewport_height,
            obs.active_modal.as_deref(),
            &obs.hud_elements,
        );
        let effective_human = self.human_override_latched || obs.human_input_detected;
        let mut effective_obs = obs.clone();
        effective_obs.human_input_detected = effective_human;

        let directive = self.planner.current_directive_for(&obs.persona_id);
        let (personal_space_cm, wanderlust) = self
            .personas
            .get(&obs.persona_id)
            .map(|p| {
                (
                    p.behavioral_priors.personal_space_cm,
                    p.behavioral_priors.wanderlust,
                )
            })
            .unwrap_or((180.0, 0.45));
        let mut frame = self.reflex.decide_in_zone(
            &effective_obs,
            &directive,
            self.posture,
            dt,
            personal_space_cm,
            wanderlust,
            self.zone_policy,
        );

        let wal_seq = self.ledger.append_tick(&ReplayTickRecord {
            tick: obs.tick,
            persona_id: obs.persona_id.clone(),
            hero_id: obs.hero_id.clone(),
            model_id: obs.model_id.clone(),
            world_key: obs.world_key.clone(),
            pos: obs.pose.pos,
            active_pose: frame
                .social
                .pose_id
                .clone()
                .unwrap_or_else(|| obs.active_pose_id.clone()),
            emotion: frame.emotion.clone(),
            move_x: frame.input.move_x,
            spoke_public: frame.social.chat_line.is_some(),
            whispered: frame.social.whisper_text.is_some(),
            emoted: frame.social.emote_action.is_some(),
            stance: frame.stance,
            posture: frame.posture,
            reflex_latency_us: frame.reflex_latency_us,
        })?;
        frame.wal_seq = Some(wal_seq);

        self.counters.ticks_processed = self.counters.ticks_processed.saturating_add(1);
        if frame.social.chat_line.is_some() {
            self.counters.public_messages_emitted =
                self.counters.public_messages_emitted.saturating_add(1);
        }
        if frame.social.whisper_text.is_some() {
            self.counters.whispers_emitted = self.counters.whispers_emitted.saturating_add(1);
        }
        if frame.social.emote_action.is_some() {
            self.counters.emotes_emitted = self.counters.emotes_emitted.saturating_add(1);
        }
        if frame.social.roll_fate_dice {
            self.counters.dice_rolls_emitted = self.counters.dice_rolls_emitted.saturating_add(1);
        }
        if frame.human_yielded {
            self.counters.human_yields = self.counters.human_yields.saturating_add(1);
        }
        if self.counters.latencies_us.len() < 4096 {
            self.counters.latencies_us.push(frame.reflex_latency_us);
        }
        self.last_observation = Some(obs.clone());
        Ok(frame)
    }

    /// Processes a single observation synchronously (used in multi-persona scenes & flight suite).
    pub async fn process_observation(
        &mut self,
        obs: &WorldObservation,
        dt: f32,
        force_roleplay_refresh: bool,
    ) -> Result<PlayerActionFrame, PlayerError> {
        let effective_human = self.human_override_latched || obs.human_input_detected;
        let mut effective_obs = obs.clone();
        effective_obs.human_input_detected = effective_human;

        if !effective_human
            && self
                .planner
                .should_refresh(&effective_obs, force_roleplay_refresh)
        {
            let persona = self.resolve_persona(&obs.persona_id, &obs.hero_id);
            let summary = self.recent_summary_for(&effective_obs);
            let phase_anchor = self.narrative_phases.active_phase_anchor();
            let (directive, est_tokens) = self
                .planner
                .refresh(&persona, &effective_obs, &summary, &phase_anchor)
                .await?;
            let _ = self.narrative_phases.record_context_allocation(est_tokens);
            let rec = format!(
                "rp-turn|persona={}|model={}|stance={:?}|emotion={}|src={}",
                directive.persona_id,
                directive.model_id,
                directive.stance,
                directive.emotion,
                directive.source
            );
            let _ = self
                .ledger
                .append_event(WAL_KIND_ROLEPLAY_TURN, rec.as_bytes())?;
        }

        self.process_observation_reflex_only(obs, dt)
    }

    /// Executes a spatially grounded social UI action guarded by BOTH `HEAV3NS-FLOW` & `HEAV3NS-MICRO`.
    pub async fn execute_spatial_ui_action(
        &mut self,
        obs: &WorldObservation,
        req: &SpatialUiRequest,
    ) -> Result<SpatialUiReceipt, PlayerError> {
        if self.human_override_latched || obs.human_input_detected {
            return Err(PlayerError::HumanOverrideActive(
                "Spatial UI action blocked while human override is active".into(),
            ));
        }
        if !self.posture.allows_spatial_ui() {
            return Err(PlayerError::PostureDenied(format!(
                "Posture {:?} forbids spatial UI dispatch",
                self.posture
            )));
        }
        validate_spatial_ui_target(self.zone_policy, req.target_id.as_deref(), &req.goal)
            .map_err(PlayerError::PostureDenied)?;

        self.micro.sync_hud(
            obs.viewport_width,
            obs.viewport_height,
            obs.active_modal.as_deref(),
            &obs.hud_elements,
        );
        let flow_status = self
            .flow
            .guard_computer_use_step(&obs.session_id, obs, req, self.posture)
            .await?;
        let receipt = self.micro.execute_spatial_ui(req, flow_status)?;

        let rec_bytes = format!(
            "spatial_ui|target={:?}|verdict={}|flow={}",
            receipt.grounded_target_id, receipt.micro_verdict, receipt.flow_guard_status
        );
        let _ = self
            .ledger
            .append_event(WAL_KIND_SPATIAL_UI, rec_bytes.as_bytes())?;
        self.counters.spatial_ui_ops = self.counters.spatial_ui_ops.saturating_add(1);
        Ok(receipt)
    }

    pub fn audit_zero_plain_json(&self) -> Result<usize, PlayerError> {
        self.ledger.audit_zero_plain_json()
    }

    pub async fn flow_healthy(&self) -> bool {
        self.flow.health_check().await
    }

    pub async fn flow_gateway_status(&self) -> FlowGatewayStatus {
        self.flow.gateway_status().await
    }

    pub async fn warmup_flow_gateway(&self) -> Result<FlowGatewayStatus, PlayerError> {
        self.flow.warmup_gateway().await
    }
}

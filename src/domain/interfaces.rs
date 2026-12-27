// [LAYER: DOMAIN]
//! Pure `I*` trait ports decoupling Core social orchestration from Infrastructure adapters (0% I/O).

use crate::domain::action_types::{ElswordSocialDispatch, SpatialUiReceipt, SpatialUiRequest};
use crate::domain::chronicle_types::{
    SiloDrBackupRecord, SiloDrScrubReport, WorldChronicleDelta, WorldChronicleEntry,
};
use crate::domain::errors::PlayerError;
use crate::domain::harness_types::{FlowGatewayStatus, RoleplayDirective, RoleplayPosture};
use crate::domain::narrative_phase_types::NarrativePhasePlan;
use crate::domain::native_types::RewindRestoreResult;
use crate::domain::observation_types::{HudElementObservation, WorldObservation};
use crate::domain::persona_types::{AgentPersona, EmergenceReport};
use crate::domain::replay_types::{ReplayTickRecord, RewindCheckpointSummary, SocialSceneSummary};
use crate::domain::silo_types::{
    CharacterMemoryLane, CharacterMemoryRecord, CharacterMemoryTier, ContextPoolQueryHit,
    ContextPoolSweepReport, MemoryRecallPacket, PersonaContextPoolSummary, PersonaIsolationTier,
    PersonaSiloSummary, SiloConsolidationReport, SiloContainmentStatus, SiloIsolationAuditReport,
};
use elsword_client_core::client_session::PlayerInput;
use std::future::Future;
use std::pin::Pin;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Living social world port: implemented by `LivingWorldSandboxEnv` (multi-persona `elsword-client-core` town/RP room).
pub trait ILivingWorldEnv: Send + Sync {
    fn list_personas(&self) -> Vec<AgentPersona>;
    fn spawn_persona(&mut self, persona: AgentPersona, spawn_x: f32) -> Result<(), PlayerError>;
    fn observe_as(&self, persona_id: &str) -> Result<WorldObservation, PlayerError>;
    fn step_persona(
        &mut self,
        persona_id: &str,
        input: &PlayerInput,
        social: &ElswordSocialDispatch,
        emotion: &str,
    ) -> Result<WorldObservation, PlayerError>;
    fn build_emergence_report(&self) -> EmergenceReport;
    fn snapshot_state_bytes(&self) -> Result<Vec<u8>, PlayerError>;
    fn restore_state_bytes(&mut self, bytes: &[u8]) -> Result<(), PlayerError>;
}

/// Modal `HEAV3NS-FLOW` roleplay & knowledge bridge port.
pub trait IFlowRoleplayGateway: Send + Sync {
    fn generate_roleplay_turn<'a>(
        &'a self,
        persona: &'a AgentPersona,
        obs: &'a WorldObservation,
        social_context_summary: &'a str,
    ) -> BoxFuture<'a, Result<RoleplayDirective, PlayerError>>;

    fn guard_computer_use_step<'a>(
        &'a self,
        session_id: &'a str,
        obs: &'a WorldObservation,
        req: &'a SpatialUiRequest,
        posture: RoleplayPosture,
    ) -> BoxFuture<'a, Result<String, PlayerError>>;

    fn reconcile_world_memory<'a>(
        &'a self,
        session_id: &'a str,
        key: &'a str,
        value: &'a str,
    ) -> BoxFuture<'a, Result<bool, PlayerError>>;

    fn fetch_context_window<'a>(
        &'a self,
        session_id: &'a str,
        max_bytes: usize,
    ) -> BoxFuture<'a, Option<String>>;

    fn gateway_status<'a>(&'a self) -> BoxFuture<'a, FlowGatewayStatus>;

    fn warmup_gateway<'a>(&'a self) -> BoxFuture<'a, Result<FlowGatewayStatus, PlayerError>>;

    fn health_check<'a>(&'a self) -> BoxFuture<'a, bool>;
}

/// `HEAV3NS-MICRO` Spatial Action Mediation, Rewind CAS, MemoryStore, & LoopBreaker port.
pub trait IMicroSpatialSubstrate: Send + Sync {
    fn sync_hud(&self, width: u32, height: u32, modal: Option<&str>, elements: &[HudElementObservation]);
    fn execute_spatial_ui(
        &self,
        req: &SpatialUiRequest,
        flow_guard_status: String,
    ) -> Result<SpatialUiReceipt, PlayerError>;
    fn save_rewind_checkpoint(
        &self,
        obs: &WorldObservation,
        label: &str,
        env_state_bytes: Vec<u8>,
    ) -> RewindCheckpointSummary;
    fn restore_rewind_checkpoint(
        &self,
        snapshot_id: &str,
    ) -> Result<(RewindRestoreResult, Vec<u8>), PlayerError>;
    fn list_rewind_checkpoints(&self) -> Vec<RewindCheckpointSummary>;
    fn spider_modal_detected(&self) -> bool;
    fn record_memory(&self, key: &str, value: &str, category: &str);
    fn search_memories(&self, query: &str) -> Vec<(String, String)>;
    fn learned_pattern_count(&self) -> usize;
    fn record_loop_signature(&self, signature: &str) -> bool;
}

/// Binary-only CRC32 WAL replay ledger port (0 plain `.json` on disk).
pub trait IReplayLedger: Send + Sync {
    fn append_tick(&self, record: &ReplayTickRecord) -> Result<u64, PlayerError>;
    fn append_event(&self, kind: u16, bytes: &[u8]) -> Result<u64, PlayerError>;
    fn frame_count(&self) -> u64;
    fn audit_zero_plain_json(&self) -> Result<usize, PlayerError>;
}

/// Privacy-balanced telemetry & RLVR emergence quality scoring port (`heav3ns-telemetry`).
pub trait ITelemetrySink: Send + Sync {
    fn record_scene(&self, summary: &SocialSceneSummary) -> f64;
    fn total_scenes_recorded(&self) -> u64;
}

/// Hermetic per-character cognitive silo & subjective memory pool (`HEAV3NS-MICRO` `BotRuntimePool`
/// + `TenantStreamSeal` + `LUMI-MEMORY/1` + `TITAN-FIREWALL` methodology).
pub trait IPersonaSiloPool: Send + Sync {
    fn ensure_silo(&self, persona: &AgentPersona);
    fn ingest_observation(&self, persona: &AgentPersona, obs: &WorldObservation) -> usize;
    fn record_turn_outcome(
        &self,
        persona: &AgentPersona,
        obs: &WorldObservation,
        directive: &RoleplayDirective,
    );
    #[allow(clippy::too_many_arguments)]
    fn write_memory(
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
    ) -> Result<CharacterMemoryRecord, PlayerError>;
    fn recall_for_turn(
        &self,
        persona: &AgentPersona,
        obs: &WorldObservation,
        max_items: usize,
    ) -> MemoryRecallPacket;
    fn consolidate_silo(
        &self,
        persona_id: &str,
        current_tick: u64,
    ) -> Result<SiloConsolidationReport, PlayerError>;
    fn list_silos(&self) -> Vec<PersonaSiloSummary>;
    fn inspect_silo(
        &self,
        persona_id: &str,
    ) -> Result<(PersonaSiloSummary, Vec<CharacterMemoryRecord>), PlayerError>;
    fn verify_all_silos(&self) -> SiloIsolationAuditReport;
    fn query_context_pool(
        &self,
        persona_id: &str,
        query: &str,
        limit: usize,
    ) -> Result<Vec<ContextPoolQueryHit>, PlayerError>;
    fn context_pool_summary(
        &self,
        persona_id: &str,
    ) -> Result<PersonaContextPoolSummary, PlayerError>;
    fn sweep_context_pool(
        &self,
        persona_id: &str,
        max_age_ms: u64,
        max_batches: usize,
        max_bytes: usize,
    ) -> Result<ContextPoolSweepReport, PlayerError>;
    fn quarantine_silo(
        &self,
        persona_id: &str,
        min_tier: PersonaIsolationTier,
        reason: &str,
    ) -> Result<SiloContainmentStatus, PlayerError>;
    fn release_silo_quarantine(
        &self,
        persona_id: &str,
        operator_note: &str,
    ) -> Result<SiloContainmentStatus, PlayerError>;
    fn containment_status(
        &self,
        persona_id: &str,
    ) -> Result<SiloContainmentStatus, PlayerError>;
    fn ingest_phase_checkpoint(
        &self,
        persona_id: &str,
        phase_id: &str,
        checkpoint_id: &str,
        summary_text: &str,
        tick: u64,
    );
    /// Hermetic per-character loop breaker (`ToolLoopBreaker` isolated per silo, `G1`).
    fn check_persona_loop_signature(&self, persona_id: &str, signature: &str) -> bool;
    /// Reads & updates this character's monotonic World Chronicle Blackboard epoch cursor.
    fn chronicle_cursor(&self, persona_id: &str) -> u64;
    fn advance_chronicle_cursor(&self, persona_id: &str, new_epoch: u64);
    /// Model-calibrated effective input token budget for this character's assigned LLM.
    fn model_input_token_budget(&self, persona_id: &str) -> usize;
    /// Lightweight O(1) in-memory conversational initiative signals `(open_thread_partners, social_energy)`
    /// avoiding full SHA-256 chain and GLXB shard re-verification during hot scene turn selection.
    fn initiative_signals(&self, persona_id: &str) -> (Vec<String>, f32);
    /// Arbiter-grade SHA-256 Disaster Recovery backups over all character silos (`ADR-0022`).
    fn create_dr_backup(&self, label: &str) -> Result<SiloDrBackupRecord, PlayerError>;
    fn scrub_dr_backups(&self) -> Result<SiloDrScrubReport, PlayerError>;
    fn recover_latest_dr_backup(&self) -> Result<(SiloDrBackupRecord, usize), PlayerError>;
    fn total_kv_folds(&self) -> u64;
    fn snapshot_all_silos_bytes(&self) -> Result<Vec<u8>, PlayerError>;
    fn restore_all_silos_bytes(&self, bytes: &[u8]) -> Result<usize, PlayerError>;
    fn flush_to_disk(&self) -> Result<usize, PlayerError>;
}

/// Strictly-public Shared World Chronicle Blackboard (`G15`–`G18`) with monotonic epoch cursors
/// so characters receive compact KV-safe deltas of public town events without secret leakage.
pub trait IWorldChronicleBlackboard: Send + Sync {
    fn current_epoch(&self) -> u64;
    fn post_public_event(
        &self,
        author_persona_id: &str,
        world_key: &str,
        category: &str,
        title: &str,
        summary: &str,
    ) -> Result<WorldChronicleEntry, PlayerError>;
    fn read_delta_since(&self, since_epoch: u64, max_entries: usize) -> WorldChronicleDelta;
    fn list_entries(&self) -> Vec<WorldChronicleEntry>;
}

/// Binary `.jsonb` persistence port for Auto-Rolling Narrative Phase Plans (`G51`–`G58`).
pub trait INarrativePhaseStore: Send + Sync {
    fn load_plan(&self) -> Option<NarrativePhasePlan>;
    fn save_plan(&self, plan: &NarrativePhasePlan) -> Result<(), PlayerError>;
}

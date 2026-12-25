// [LAYER: UI]
#![forbid(unsafe_code)]
//! Composition Root for `heav3ns-player` — Emergent Roleplay, Unique Chat & Living World
//! Inhabitation Harness for `HEAV3NS-CLIENT` uniting `elsword-client-core` (2.5D LineMap towns
//! & KNC social wire), `HEAV3NS-MICRO` (4-Scout Social Legion, Pencil-First Draft Preview,
//! Outcome-Verified CUA Settlement, SHA-256 Branchable Rewind CAS, 4-Breakpoint Hysteresis KV,
//! RLVR Emergence Telemetry, Native MCP), and Modal `HEAV3NS-FLOW` (`meta-models/Muse-Glimmer-1.5-30B-NVFP4`).

pub mod core;
pub mod domain;
pub mod infrastructure;
pub mod personas;
pub mod plumbing;
pub mod ui;

use crate::core::flight_suite::{
    run_flight_suite, DoctorCheck, DoctorReport, FlightDependencies, FlightSuiteReport,
};
use crate::core::harness_orchestrator::PlayerHarness;
use crate::core::scenario_presets::build_world_preset;
use crate::domain::errors::PlayerError;
use crate::domain::harness_types::RoleplayPosture;
use crate::domain::interfaces::{
    IFlowRoleplayGateway, ILivingWorldEnv, IMicroSpatialSubstrate, INarrativePhaseStore,
    IPersonaSiloPool, IReplayLedger, ITelemetrySink, IWorldChronicleBlackboard,
};
use crate::domain::native_types::KncSocialWireReport;
use crate::domain::persona_types::AgentPersona;
use crate::infrastructure::binary_replay_ledger::BinaryReplayLedger;
pub use crate::infrastructure::flow_gateway_client::{
    is_modal_url, FlowGatewayClient, FlowGatewayConfig, DEFAULT_FLOW_BINARY_PATH,
    DEFAULT_MODAL_MODEL,
};
use crate::infrastructure::knc_protocol_driver::KncProtocolDriver;
use crate::infrastructure::living_world_env::LivingWorldSandboxEnv;
use crate::infrastructure::micro_spatial_adapter::MicroSpatialAdapter;
use crate::infrastructure::micro_telemetry_sink::MicroTelemetrySink;
use crate::infrastructure::persona_silo_pool::PersonaSiloPool;
use crate::infrastructure::phase_plan_store::FileNarrativePhaseStore;
pub use crate::infrastructure::server_rp_room_client::{
    HeavensServerRpRoomClient, PopulatedRpSlotSession, RpRoomPopulationReport,
    ServerRpChronicleEntry, ServerRpRoomConfig, ServerRpRoomRecord, ServerRpSlotRecord,
    DEFAULT_HEAV3NS_SERVER_URL,
};
use crate::infrastructure::world_chronicle_blackboard::WorldChronicleBlackboard;
pub use crate::plumbing::rp_room_policy::{
    validate_room_mode, validate_rp_slot_index, validate_server_rp_endpoint,
    validate_spatial_ui_target, validate_zone_entry, ZoneContainmentPolicy, ZoneKind,
    RP_ROOM_CHANNEL_ID, RP_ROOM_MAX_SLOTS, RP_ROOM_MODE,
};
pub use crate::personas::blueprint::{
    BehavioralPriors, PersonaBlueprint, PersonaFactoryDescriptor, PersonaSpawnOptions,
    SpeechRegister,
};
pub use crate::personas::factory::{
    CohortFactory, CohortPresetDescriptor, CustomBlueprintFactory, IPersonaFactory, PersonaBuilder,
    PersonaFactoryRegistry,
};
use crate::personas::builtin_persona_cast;
use crate::plumbing::roleplay_catalog::{builtin_story_templates, find_story_template};
use std::path::Path;
use std::sync::Arc;

pub const DEFAULT_CLIENT_REPO_PATH: &str =
    "/Users/bozoegg/Downloads/HEAV3NS-GAME/HEAV3NS-CLIENT-main";
pub const DEFAULT_MICRO_REPO_PATH: &str = "/Users/bozoegg/Desktop/HEAV3NS-MICRO copy";
pub const DEFAULT_FLOW_REPO_PATH: &str = "/Users/bozoegg/Desktop/HEAV3NS-FLOW";

pub struct HarnessStack {
    pub harness: PlayerHarness,
    pub flow: Arc<FlowGatewayClient>,
    pub micro: Arc<MicroSpatialAdapter>,
    pub silos: Arc<PersonaSiloPool>,
    pub chronicle: Arc<WorldChronicleBlackboard>,
    pub phase_store: Arc<FileNarrativePhaseStore>,
    pub ledger: Arc<BinaryReplayLedger>,
    pub telemetry: Arc<MicroTelemetrySink>,
}

/// Builds a complete wired `PlayerHarness` stack seeded with all 8 `HEAV3NS-CLIENT` personas,
/// persistent binary-JSONB per-character cognitive silos, World Chronicle Blackboard, and
/// persistent Auto-Rolling Narrative Phase store (`0` plain `.json`).
pub fn build_harness_stack(
    data_dir: impl AsRef<Path>,
    posture: RoleplayPosture,
    flow_cfg: FlowGatewayConfig,
) -> Result<HarnessStack, PlayerError> {
    let default_model = flow_cfg.model.clone();
    let flow = Arc::new(FlowGatewayClient::new(flow_cfg)?);
    let micro = Arc::new(MicroSpatialAdapter::new());
    let silos = Arc::new(PersonaSiloPool::open_persistent(&data_dir)?);
    let chronicle = Arc::new(WorldChronicleBlackboard::open_persistent(&data_dir)?);
    let phase_store = Arc::new(FileNarrativePhaseStore::open_persistent(&data_dir)?);
    let (ledger_raw, _recovery) = BinaryReplayLedger::open(&data_dir)?;
    let ledger = Arc::new(ledger_raw);
    let telemetry = Arc::new(MicroTelemetrySink::new());

    let mut harness = PlayerHarness::new(
        posture,
        default_model.clone(),
        Arc::clone(&flow) as Arc<dyn IFlowRoleplayGateway>,
        Arc::clone(&micro) as Arc<dyn IMicroSpatialSubstrate>,
        Arc::clone(&silos) as Arc<dyn IPersonaSiloPool>,
        Arc::clone(&chronicle) as Arc<dyn IWorldChronicleBlackboard>,
        Some(Arc::clone(&phase_store) as Arc<dyn INarrativePhaseStore>),
        Arc::clone(&ledger) as Arc<dyn IReplayLedger>,
        Arc::clone(&telemetry) as Arc<dyn ITelemetrySink>,
        600,
    );
    for tmpl in builtin_persona_cast(&default_model) {
        harness.register_persona(AgentPersona::from(tmpl));
    }

    Ok(HarnessStack {
        harness,
        flow,
        micro,
        silos,
        chronicle,
        phase_store,
        ledger,
        telemetry,
    })
}

/// Builds a multi-inhabitant Elrios town / Roleplay Story Room sandbox.
pub fn build_living_world(
    session_id: &str,
    story_or_world: &str,
) -> Result<LivingWorldSandboxEnv, PlayerError> {
    let story = find_story_template(story_or_world);
    let preset = build_world_preset(&story.world_slug);
    Ok(LivingWorldSandboxEnv::new(
        session_id,
        story,
        preset.segments,
    ))
}

/// Convenience helper spawning a list of `(hero_or_factory, optional_model_override)` into a living world
/// using the canonical `PersonaFactoryRegistry`.
pub fn spawn_persona_cohort(
    world: &mut LivingWorldSandboxEnv,
    specs: &[(String, Option<String>)],
    default_model: &str,
) -> Result<Vec<AgentPersona>, PlayerError> {
    let registry = PersonaFactoryRegistry::with_builtin_heroes();
    let mut spawned = Vec::with_capacity(specs.len());
    let count = specs.len().max(1);
    for (idx, (hero_query, model_opt)) in specs.iter().enumerate() {
        let opts = match model_opt {
            Some(ref m) if !m.trim().is_empty() => PersonaSpawnOptions::with_model(m.trim()),
            _ => PersonaSpawnOptions::default(),
        };
        let bp = registry
            .create(hero_query, default_model, &opts)
            .ok_or_else(|| {
                PlayerError::PersonaNotFound(format!("Persona factory '{hero_query}' not found"))
            })?;
        let p = AgentPersona::from(bp);
        let offset = (idx as f32 - ((count - 1) as f32) / 2.0) * 190.0;
        world.spawn_persona(p.clone(), offset)?;
        spawned.push(p);
    }
    Ok(spawned)
}

/// Spawns a curated emergent society preset (`CohortFactory`) such as `velder_mystery_salon`,
/// `hearthfire_storytellers`, `model_mirror_experiment`, or `all_eight_festival`.
pub fn spawn_cohort_preset(
    world: &mut LivingWorldSandboxEnv,
    preset_id: &str,
    primary_model: &str,
    contrast_models: &[String],
) -> Result<Vec<AgentPersona>, PlayerError> {
    let registry = PersonaFactoryRegistry::with_builtin_heroes();
    let blueprints =
        CohortFactory::build_cohort(&registry, preset_id, primary_model, contrast_models);
    let mut spawned = Vec::with_capacity(blueprints.len());
    let count = blueprints.len().max(1);
    for (idx, bp) in blueprints.into_iter().enumerate() {
        let p = AgentPersona::from(bp);
        let offset = (idx as f32 - ((count - 1) as f32) / 2.0) * 190.0;
        world.spawn_persona(p.clone(), offset)?;
        spawned.push(p);
    }
    Ok(spawned)
}

/// Runs the 6-check Preflight Doctor (`PD-01..PD-06`) verifying Client, Micro, Modal Flow, Storage, Personas & KNC Social Wire.
pub async fn run_preflight_doctor(
    data_dir: impl AsRef<Path>,
    flow_cfg: FlowGatewayConfig,
) -> Result<DoctorReport, PlayerError> {
    let mut checks = Vec::with_capacity(6);

    // PD-01: Native elsword-client-core 2.5D LineMap town boot
    let world_ok = build_living_world("doctor-world", "tpl_courtyard_tea").is_ok();
    checks.push(DoctorCheck {
        id: "PD-01".to_string(),
        name: "HEAV3NS-CLIENT Native 2.5D Town LineMap Core".to_string(),
        passed: world_ok,
        detail: format!(
            "Linked elsword-client-core; client repo present={}",
            Path::new(DEFAULT_CLIENT_REPO_PATH).exists()
        ),
    });

    // PD-02: HEAV3NS-MICRO Spatial, SPIDER, Rewind CAS & Telemetry Substrate
    let micro = MicroSpatialAdapter::new();
    let region_count = micro.observe_environment_region_count();
    checks.push(DoctorCheck {
        id: "PD-02".to_string(),
        name: "HEAV3NS-MICRO Spatial, SPIDER, Rewind CAS & RLVR Telemetry".to_string(),
        passed: region_count > 0,
        detail: format!(
            "VirtualDisplay regions={region_count}, micro repo present={}",
            Path::new(DEFAULT_MICRO_REPO_PATH).exists()
        ),
    });

    // PD-03: HEAV3NS-FLOW Modal / Local Roleplay AI Gateway
    let default_model = flow_cfg.model.clone();
    let flow = FlowGatewayClient::new(flow_cfg)?;
    let status = flow.gateway_status().await;
    let bin_exists = Path::new(DEFAULT_FLOW_BINARY_PATH).exists();
    checks.push(DoctorCheck {
        id: "PD-03".to_string(),
        name: "HEAV3NS-FLOW Modal AI Gateway & Multi-Model Provider".to_string(),
        passed: status.healthy || bin_exists || flow.config().offline_fallback,
        detail: format!(
            "url={} modal={} model={} healthy={} ready={} models={} shards={} kv_cache={} local_bin={} offline_fallback={}",
            status.base_url,
            status.is_modal_endpoint,
            status.model,
            status.healthy,
            status.ready,
            status.models_count,
            status.shards_count,
            status.kv_cache_available,
            bin_exists,
            flow.config().offline_fallback
        ),
    });

    // PD-04: Binary-Only CRC32 WAL & Zero Plain .json Audit
    let (ledger, rec) = BinaryReplayLedger::open(&data_dir)?;
    let json_count = ledger.audit_zero_plain_json()?;
    checks.push(DoctorCheck {
        id: "PD-04".to_string(),
        name: "Binary CRC32 WAL (HPLR v1) & Zero Plain .json Audit".to_string(),
        passed: json_count == 0,
        detail: format!(
            "wal={} recovered_frames={} clean={} plain_json_files={json_count}",
            ledger.wal_path().display(),
            rec.recovered_frames,
            rec.clean
        ),
    });

    // PD-05: Full 8-Hero Persona Cast & 8 Curated Story Templates
    let cast = builtin_persona_cast(&default_model);
    let stories = builtin_story_templates();
    checks.push(DoctorCheck {
        id: "PD-05".to_string(),
        name: "All-8-Hero Roleplay Cast & Interactive Story Templates".to_string(),
        passed: cast.len() == 8 && stories.len() == 8,
        detail: format!(
            "inhabitants={} story_templates={} worlds=15",
            cast.len(),
            stories.len()
        ),
    });

    // PD-06: Native Elsword KNC Social Wire Parity (SA Handshake + Chat + Whisper + Town Pose)
    let knc = KncProtocolDriver::verify_social_wire_parity()?;
    checks.push(DoctorCheck {
        id: "PD-06".to_string(),
        name: "Native Elsword KNC Social Wire Parity (SA + Chat + Whisper + UDP)".to_string(),
        passed: knc.all_checks_passed,
        detail: format!(
            "sa_spi={:?} pub_chat={}B whisper={}B udp_pose={}B decoded_uid={:?}",
            knc.sa_handshake_spi,
            knc.tcp_public_chat_bytes,
            knc.tcp_whisper_chat_bytes,
            knc.udp_town_pose_broadcast_bytes,
            knc.udp_loopback_decoded_unit_uid
        ),
    });

    let all_passed = checks.iter().all(|c| c.passed);
    Ok(DoctorReport { all_passed, checks })
}

/// Composition-root helper verifying native `elsword-client-core` KNC social wire parity.
pub fn verify_knc_social_wire() -> Result<KncSocialWireReport, PlayerError> {
    KncProtocolDriver::verify_social_wire_parity()
}

/// Composition-root helper constructing an `IFlowRoleplayGateway` from `FlowGatewayConfig`.
pub fn build_flow_gateway(
    cfg: FlowGatewayConfig,
) -> Result<Arc<dyn IFlowRoleplayGateway>, PlayerError> {
    Ok(Arc::new(FlowGatewayClient::new(cfg)?))
}

/// Composition-root helper spawning a local `heav3ns-flow` LLM silo child process.
pub fn spawn_local_flow_silo(
    bin: &std::path::PathBuf,
    addr: &str,
    data_dir: &str,
) -> Result<std::process::Child, PlayerError> {
    FlowGatewayClient::spawn_local_flow_silo(bin, addr, data_dir)
}

/// Composition-root binary WAL audit summary (`plain_json_files, frames, valid_bytes, dropped_tail_bytes, clean`).
pub fn audit_binary_wal(
    data_dir: impl AsRef<Path>,
) -> Result<(usize, usize, usize, usize, bool), PlayerError> {
    let (ledger, rec) = BinaryReplayLedger::open(data_dir)?;
    let json_count = ledger.audit_zero_plain_json()?;
    let frames = ledger.read_all_frames()?;
    Ok((
        json_count,
        frames.len(),
        rec.valid_bytes,
        rec.dropped_tail_bytes,
        rec.clean,
    ))
}

/// Runs the 10-scenario deterministic Roleplay & Emergence Flight Suite (`RP-01..RP-10`).
pub async fn run_default_flight_suite(
    data_dir: impl AsRef<Path>,
    flow_cfg: FlowGatewayConfig,
) -> Result<FlightSuiteReport, PlayerError> {
    let default_model = flow_cfg.model.clone();
    let stack = build_harness_stack(data_dir, RoleplayPosture::RoleplayActive, flow_cfg)?;
    let deps = FlightDependencies {
        default_model,
        flow: Arc::clone(&stack.flow) as Arc<dyn IFlowRoleplayGateway>,
        micro: Arc::clone(&stack.micro) as Arc<dyn IMicroSpatialSubstrate>,
        silos: Arc::clone(&stack.silos) as Arc<dyn IPersonaSiloPool>,
        chronicle: Arc::clone(&stack.chronicle) as Arc<dyn IWorldChronicleBlackboard>,
        phase_store: Some(Arc::clone(&stack.phase_store) as Arc<dyn INarrativePhaseStore>),
        ledger: Arc::clone(&stack.ledger) as Arc<dyn IReplayLedger>,
        telemetry: Arc::clone(&stack.telemetry) as Arc<dyn ITelemetrySink>,
    };

    run_flight_suite(deps, |sid, story| {
        let env = build_living_world(sid, story)?;
        Ok(Box::new(env) as Box<dyn ILivingWorldEnv>)
    })
    .await
}

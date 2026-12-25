// [LAYER: CORE]
//! Deterministic Zero-Key 10-Scenario Roleplay & Emergence Flight Suite (`RP-01..RP-10`).

use crate::core::harness_orchestrator::PlayerHarness;
use crate::domain::action_types::SpatialUiRequest;
use crate::domain::errors::PlayerError;
use crate::domain::harness_types::RoleplayPosture;
use crate::domain::interfaces::{
    IFlowRoleplayGateway, ILivingWorldEnv, IMicroSpatialSubstrate, INarrativePhaseStore,
    IPersonaSiloPool, IReplayLedger, ITelemetrySink, IWorldChronicleBlackboard,
};
use crate::domain::native_types::{CuaBatchStep, RoleplayPencilDraft};
use crate::domain::persona_types::AgentPersona;
use crate::personas::blueprint::PersonaSpawnOptions;
use crate::personas::{builtin_persona_cast, create_persona_blueprint};
use crate::plumbing::roleplay_catalog::{
    builtin_story_templates, evaluate_story_dice_roll, RoleplayMood,
};
use crate::plumbing::world_atlas::plan_world_route;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlightScenarioReport {
    pub id: String,
    pub name: String,
    pub passed: bool,
    pub elapsed_ms: u64,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlightSuiteReport {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub total_elapsed_ms: u64,
    pub scenarios: Vec<FlightScenarioReport>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorCheck {
    pub id: String,
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorReport {
    pub all_passed: bool,
    pub checks: Vec<DoctorCheck>,
}

pub struct FlightDependencies {
    pub default_model: String,
    pub flow: Arc<dyn IFlowRoleplayGateway>,
    pub micro: Arc<dyn IMicroSpatialSubstrate>,
    pub silos: Arc<dyn IPersonaSiloPool>,
    pub chronicle: Arc<dyn IWorldChronicleBlackboard>,
    pub phase_store: Option<Arc<dyn INarrativePhaseStore>>,
    pub ledger: Arc<dyn IReplayLedger>,
    pub telemetry: Arc<dyn ITelemetrySink>,
}

/// Runs all 10 deterministic offline Roleplay & Emergence flight checks (`RP-01..RP-10`).
pub async fn run_flight_suite<F>(
    deps: FlightDependencies,
    mut make_world: F,
) -> Result<FlightSuiteReport, PlayerError>
where
    F: FnMut(&str, &str) -> Result<Box<dyn ILivingWorldEnv>, PlayerError>,
{
    let suite_start = Instant::now();
    let mut scenarios = Vec::with_capacity(10);

    // RP-01: Multi-Persona, Multi-Model Emergent Social Scene & Fingerprints
    {
        let t0 = Instant::now();
        let mut world = make_world("flight-rp01", "tpl_courtyard_tea")?;
        let aisha = AgentPersona::from(create_persona_blueprint(
            "aisha",
            "meta-models/Muse-Glimmer-1.5-30B-NVFP4",
            &PersonaSpawnOptions::with_model("meta-models/Muse-Glimmer-1.5-30B-NVFP4"),
        ));
        let raven = AgentPersona::from(create_persona_blueprint(
            "raven",
            "claude-sonnet-4",
            &PersonaSpawnOptions::with_model("claude-sonnet-4"),
        ));
        let eve = AgentPersona::from(create_persona_blueprint(
            "eve",
            "meta-models/Muse-Glimmer-1.5-30B-NVFP4",
            &PersonaSpawnOptions::with_model("meta-models/Muse-Glimmer-1.5-30B-NVFP4"),
        ));

        world.spawn_persona(aisha, -260.0)?;
        world.spawn_persona(raven, 40.0)?;
        world.spawn_persona(eve, 260.0)?;

        let mut harness = PlayerHarness::new(
            RoleplayPosture::RoleplayActive,
            deps.default_model.clone(),
            Arc::clone(&deps.flow),
            Arc::clone(&deps.micro),
            Arc::clone(&deps.silos),
            Arc::clone(&deps.chronicle),
            deps.phase_store.clone(),
            Arc::clone(&deps.ledger),
            Arc::clone(&deps.telemetry),
            250,
        );
        let summary = harness
            .run_social_scene(world.as_mut(), 6, 6, 1.0 / 60.0)
            .await?;
        let passed = summary.emergence.total_messages >= 4
            && summary.emergence.model_fingerprints.len() == 2
            && summary.emergence.emergence_index > 0.35
            && !summary.emergence.relationships.is_empty();
        scenarios.push(FlightScenarioReport {
            id: "RP-01".to_string(),
            name: "Multi-Persona Multi-Model Emergent Scene & Fingerprints".to_string(),
            passed,
            elapsed_ms: t0.elapsed().as_millis() as u64,
            detail: format!(
                "msgs={} whispers={} models={} emergence={:.3} novelty={:.2}",
                summary.emergence.total_messages,
                summary.emergence.whispers_sent,
                summary.emergence.model_fingerprints.len(),
                summary.emergence.emergence_index,
                summary.emergence.avg_utterance_novelty
            ),
        });
    }

    // RP-02: All 8 HEAV3NS-CLIENT Heroes First-Class Peaceful Inhabitants (Zero Combat Keys!)
    {
        let t0 = Instant::now();
        let mut world = make_world("flight-rp02", "tpl_hamel_stargaze")?;
        let cast = builtin_persona_cast(&deps.default_model);
        for (idx, tmpl) in cast.iter().enumerate() {
            let x = -560.0 + (idx as f32) * 160.0;
            world.spawn_persona(AgentPersona::from(tmpl.clone()), x)?;
        }
        let mut harness = PlayerHarness::new(
            RoleplayPosture::WorldAutonomous,
            deps.default_model.clone(),
            Arc::clone(&deps.flow),
            Arc::clone(&deps.micro),
            Arc::clone(&deps.silos),
            Arc::clone(&deps.chronicle),
            deps.phase_store.clone(),
            Arc::clone(&deps.ledger),
            Arc::clone(&deps.telemetry),
            250,
        );
        let mut zero_combat = true;
        for tmpl in &cast {
            let obs = world.observe_as(&tmpl.persona_id)?;
            let frame = harness.process_observation(&obs, 1.0 / 60.0, true).await?;
            if frame.input.attack_z
                || frame.input.attack_x
                || frame.input.skill_slot != 0
                || frame.input.awake
            {
                zero_combat = false;
            }
        }
        let passed = cast.len() == 8 && zero_combat;
        scenarios.push(FlightScenarioReport {
            id: "RP-02".to_string(),
            name: "All 8 Heroes Peaceful World Inhabitation (Zero Combat Keys)".to_string(),
            passed,
            elapsed_ms: t0.elapsed().as_millis() as u64,
            detail: format!("heroes_inhabiting={} zero_combat_keys={zero_combat}", cast.len()),
        });
    }

    // RP-03: Instant Human Override & 5-Stop RoleplayPosture Containment
    {
        let t0 = Instant::now();
        let mut world = make_world("flight-rp03", "tpl_hope_bridge")?;
        let rena = AgentPersona::from(create_persona_blueprint(
            "rena",
            &deps.default_model,
            &PersonaSpawnOptions::default(),
        ));
        world.spawn_persona(rena.clone(), -100.0)?;
        let mut harness = PlayerHarness::new(
            RoleplayPosture::ObserveOnly,
            deps.default_model.clone(),
            Arc::clone(&deps.flow),
            Arc::clone(&deps.micro),
            Arc::clone(&deps.silos),
            Arc::clone(&deps.chronicle),
            deps.phase_store.clone(),
            Arc::clone(&deps.ledger),
            Arc::clone(&deps.telemetry),
            250,
        );
        let obs = world.observe_as(&rena.persona_id)?;
        let f_obs = harness.process_observation(&obs, 1.0 / 60.0, false).await?;
        harness.set_posture(RoleplayPosture::WorldAutonomous);
        harness.set_human_override(true);
        let f_ov = harness.process_observation(&obs, 1.0 / 60.0, false).await?;
        let passed = f_obs.input.move_x == 0
            && f_obs.social.chat_line.is_none()
            && f_ov.human_yielded
            && f_ov.input.move_x == 0
            && f_ov.social.chat_line.is_none();
        scenarios.push(FlightScenarioReport {
            id: "RP-03".to_string(),
            name: "Instant Human Override & 5-Stop Social Posture Gate".to_string(),
            passed,
            elapsed_ms: t0.elapsed().as_millis() as u64,
            detail: format!(
                "observe_reason={} override_yielded={}",
                f_obs.reflex_reason, f_ov.human_yielded
            ),
        });
    }

    // RP-04: HEAV3NS-MICRO Spatial UI Mediation & Branchable SHA-256 Rewind Timeline Restore
    {
        let t0 = Instant::now();
        let mut world = make_world("flight-rp04", "tpl_courtyard_tea")?;
        let ara = AgentPersona::from(create_persona_blueprint(
            "ara",
            &deps.default_model,
            &PersonaSpawnOptions::default(),
        ));
        let chung = AgentPersona::from(create_persona_blueprint(
            "chung",
            &deps.default_model,
            &PersonaSpawnOptions::default(),
        ));
        world.spawn_persona(ara.clone(), -150.0)?;
        world.spawn_persona(chung.clone(), 120.0)?;

        let mut harness = PlayerHarness::new(
            RoleplayPosture::WorldAutonomous,
            deps.default_model.clone(),
            Arc::clone(&deps.flow),
            Arc::clone(&deps.micro),
            Arc::clone(&deps.silos),
            Arc::clone(&deps.chronicle),
            deps.phase_store.clone(),
            Arc::clone(&deps.ledger),
            Arc::clone(&deps.telemetry),
            250,
        );
        let obs0 = world.observe_as(&ara.persona_id)?;
        let receipt = harness
            .execute_spatial_ui_action(
                &obs0,
                &SpatialUiRequest {
                    target_id: Some("btn-poses".to_string()),
                    som_id: Some(2),
                    action: "click".to_string(),
                    value: None,
                    goal: "Open Poses & Emotes drawer".to_string(),
                },
            )
            .await?;
        let snap =
            harness.save_rewind_checkpoint(&obs0, "rp04_branch", world.snapshot_state_bytes()?)?;
        let _ = harness
            .run_social_scene(world.as_mut(), 2, 4, 1.0 / 60.0)
            .await?;
        let diverged_msgs = world.build_emergence_report().total_messages;
        let restored = harness.restore_rewind_checkpoint(&snap.snapshot_id, Some(world.as_mut()))?;
        let rewound_msgs = world.build_emergence_report().total_messages;
        let passed = receipt.allowed
            && diverged_msgs > 0
            && rewound_msgs == 0
            && restored.state_sha256 == snap.state_sha256;
        scenarios.push(FlightScenarioReport {
            id: "RP-04".to_string(),
            name: "HEAV3NS-MICRO Spatial Mediation & Branchable SHA-256 Rewind".to_string(),
            passed,
            elapsed_ms: t0.elapsed().as_millis() as u64,
            detail: format!(
                "verdict={} diverged_msgs={diverged_msgs}->rewound={rewound_msgs} sha={}",
                receipt.micro_verdict,
                &restored.state_sha256[..12]
            ),
        });
    }

    // RP-05: 4-Scout Parallel Social Legion + Hysteresis KV + Modal HEAV3NS-FLOW Planner
    {
        let t0 = Instant::now();
        let mut world = make_world("flight-rp05", "tpl_velder_shadows")?;
        let elesis = AgentPersona::from(create_persona_blueprint(
            "elesis",
            &deps.default_model,
            &PersonaSpawnOptions::default(),
        ));
        let raven = AgentPersona::from(create_persona_blueprint(
            "raven",
            &deps.default_model,
            &PersonaSpawnOptions::default(),
        ));
        world.spawn_persona(elesis.clone(), -220.0)?;
        world.spawn_persona(raven, 180.0)?;

        let mut harness = PlayerHarness::new(
            RoleplayPosture::RoleplayActive,
            deps.default_model.clone(),
            Arc::clone(&deps.flow),
            Arc::clone(&deps.micro),
            Arc::clone(&deps.silos),
            Arc::clone(&deps.chronicle),
            deps.phase_store.clone(),
            Arc::clone(&deps.ledger),
            Arc::clone(&deps.telemetry),
            250,
        );
        let obs = world.observe_as(&elesis.persona_id)?;
        let legion = harness.consult_social_legion(&obs)?;
        let _ = harness.process_observation(&obs, 1.0 / 60.0, true).await?;
        let dir = harness.current_directive();
        let silo_audit = harness.verify_silo_isolation();
        let passed = legion.specialist_insights.len() == 4
            && silo_audit.all_chains_verified
            && silo_audit.zero_cross_persona_leakage
            && !dir.internal_thought.is_empty()
            && (dir.say.is_some() || dir.whisper_text.is_some() || dir.emote_action.is_some());
        scenarios.push(FlightScenarioReport {
            id: "RP-05".to_string(),
            name: "4-Scout Social Legion + Cognitive Silos + Modal HEAV3NS-FLOW".to_string(),
            passed,
            elapsed_ms: t0.elapsed().as_millis() as u64,
            detail: format!(
                "scouts={} legion_us={} silos={} chains_ok={} zero_leak={} stance={:?} src={}",
                legion.specialist_insights.len(),
                legion.elapsed_us,
                silo_audit.total_silos,
                silo_audit.all_chains_verified,
                silo_audit.zero_cross_persona_leakage,
                dir.stance,
                dir.source
            ),
        });
    }

    // RP-06: Binary CRC32 WAL, Zero Plain .json Audit & RLVR Emergence Telemetry
    {
        let t0 = Instant::now();
        let json_files = deps.ledger.audit_zero_plain_json()?;
        let wal_frames = deps.ledger.frame_count();
        let scenes = deps.telemetry.total_scenes_recorded();
        let passed = json_files == 0 && wal_frames > 0 && scenes > 0;
        scenarios.push(FlightScenarioReport {
            id: "RP-06".to_string(),
            name: "Binary CRC32 WAL, Zero Plain .json Audit & RLVR Emergence Telemetry".to_string(),
            passed,
            elapsed_ms: t0.elapsed().as_millis() as u64,
            detail: format!(
                "plain_json_files={json_files} wal_frames={wal_frames} telemetry_scenes={scenes}"
            ),
        });
    }

    // RP-07: Pencil-First Roleplay Draft Preview (Novelty & Repetition Guard)
    {
        let t0 = Instant::now();
        let mut harness = PlayerHarness::new(
            RoleplayPosture::RoleplayActive,
            deps.default_model.clone(),
            Arc::clone(&deps.flow),
            Arc::clone(&deps.micro),
            Arc::clone(&deps.silos),
            Arc::clone(&deps.chronicle),
            deps.phase_store.clone(),
            Arc::clone(&deps.ledger),
            Arc::clone(&deps.telemetry),
            250,
        );
        let aisha = AgentPersona::from(create_persona_blueprint(
            "aisha",
            &deps.default_model,
            &PersonaSpawnOptions::default(),
        ));
        let history = vec!["The lantern light shimmers over Ruben Village tonight.".to_string()];
        let fresh = harness.preview_roleplay_draft(
            &aisha,
            "ruben_village",
            &RoleplayPencilDraft {
                persona_id: aisha.persona_id.clone(),
                say: Some("Observe these crystalline glyphs humming beside the fountain!".into()),
                emote_action: None,
                whisper_to: None,
                whisper_text: None,
                pose_id: Some("stargaze".into()),
                move_x: 1,
                walk_ticks: 12,
            },
            &history,
            1.0 / 60.0,
        )?;
        let stale = harness.preview_roleplay_draft(
            &aisha,
            "ruben_village",
            &RoleplayPencilDraft {
                persona_id: aisha.persona_id.clone(),
                say: Some("The lantern light shimmers over Ruben Village tonight.".into()),
                emote_action: None,
                whisper_to: None,
                whisper_text: None,
                pose_id: Some("stargaze".into()),
                move_x: 0,
                walk_ticks: 4,
            },
            &history,
            1.0 / 60.0,
        )?;
        let passed = fresh.safe_to_speak && !stale.safe_to_speak && stale.repetition_risk;
        scenarios.push(FlightScenarioReport {
            id: "RP-07".to_string(),
            name: "Pencil-First Roleplay Draft Preview (Novelty & Repetition Guard)".to_string(),
            passed,
            elapsed_ms: t0.elapsed().as_millis() as u64,
            detail: format!(
                "fresh_nov={:.2} fresh_safe={} stale_nov={:.2} stale_blocked={}",
                fresh.lexical_novelty, fresh.safe_to_speak, stale.lexical_novelty, stale.repetition_risk
            ),
        });
    }

    // RP-08: Outcome-Verified Social CUA Batch Settlement (Canonical Dedup + Stale som_id Halt)
    {
        let t0 = Instant::now();
        let mut world = make_world("flight-rp08", "tpl_courtyard_tea")?;
        let els = AgentPersona::from(create_persona_blueprint(
            "elsword",
            &deps.default_model,
            &PersonaSpawnOptions::default(),
        ));
        world.spawn_persona(els.clone(), 0.0)?;
        let mut harness = PlayerHarness::new(
            RoleplayPosture::WorldAutonomous,
            deps.default_model.clone(),
            Arc::clone(&deps.flow),
            Arc::clone(&deps.micro),
            Arc::clone(&deps.silos),
            Arc::clone(&deps.chronicle),
            deps.phase_store.clone(),
            Arc::clone(&deps.ledger),
            Arc::clone(&deps.telemetry),
            250,
        );
        let obs = world.observe_as(&els.persona_id)?;
        let batch = vec![
            CuaBatchStep {
                request: SpatialUiRequest {
                    target_id: Some("btn-roleplay-room".to_string()),
                    som_id: Some(1),
                    action: "click".to_string(),
                    value: None,
                    goal: "Open Roleplay Rooms".to_string(),
                },
                stop_on_noop: false,
            },
            CuaBatchStep {
                request: SpatialUiRequest {
                    target_id: Some("btn-roleplay-room".to_string()),
                    som_id: Some(1),
                    action: "click".to_string(),
                    value: None,
                    goal: "Duplicate click Roleplay Rooms".to_string(),
                },
                stop_on_noop: false,
            },
            CuaBatchStep {
                request: SpatialUiRequest {
                    target_id: None,
                    som_id: Some(3),
                    action: "click".to_string(),
                    value: None,
                    goal: "Stale som_id click after modal opened".to_string(),
                },
                stop_on_noop: false,
            },
        ];
        let rep = harness.execute_spatial_ui_batch(&obs, &batch).await?;
        let passed = rep.useful_steps == 1
            && rep.neutral_steps == 1
            && rep.halted_early
            && rep
                .halt_reason
                .as_deref()
                .map(|r| r.contains("CUA_BATCH_STALE_SOM_HALT"))
                .unwrap_or(false);
        scenarios.push(FlightScenarioReport {
            id: "RP-08".to_string(),
            name: "Outcome-Verified Social CUA Batch (Dedup + Stale som_id Halt)".to_string(),
            passed,
            elapsed_ms: t0.elapsed().as_millis() as u64,
            detail: format!(
                "useful={} dedup={} halted={} reason={:?}",
                rep.useful_steps, rep.neutral_steps, rep.halted_early, rep.halt_reason
            ),
        });
    }

    // RP-09: Interactive Story Room Mechanics (8 Templates, 5 Moods, d20 Fate Dice)
    {
        let t0 = Instant::now();
        let templates = builtin_story_templates();
        let roll = evaluate_story_dice_roll("Elesis", 20, 42);
        let moods_ok = RoleplayMood::parse("hearthfire") == Some(RoleplayMood::Hearthfire)
            && RoleplayMood::parse("arcane") == Some(RoleplayMood::Arcane);
        let passed = templates.len() == 8 && (1..=20).contains(&roll.roll) && moods_ok;
        scenarios.push(FlightScenarioReport {
            id: "RP-09".to_string(),
            name: "Interactive Story Room Catalog (8 Templates, 5 Moods, d20 Dice)".to_string(),
            passed,
            elapsed_ms: t0.elapsed().as_millis() as u64,
            detail: format!(
                "templates={} d20_roll={}({})",
                templates.len(),
                roll.roll,
                roll.label
            ),
        });
    }

    // RP-10: Elrios 15-World Continent Atlas Route Planner
    {
        let t0 = Instant::now();
        let route = plan_world_route("ruben_village", "hamel_village");
        let passed = route.reachable && route.total_hops == 11 && route.requires_ship_crossing;
        scenarios.push(FlightScenarioReport {
            id: "RP-10".to_string(),
            name: "Elrios 15-World Continent Atlas Route Planner".to_string(),
            passed,
            elapsed_ms: t0.elapsed().as_millis() as u64,
            detail: format!(
                "ruben->hamel hops={} ship_crossing={}",
                route.total_hops, route.requires_ship_crossing
            ),
        });
    }

    let passed = scenarios.iter().filter(|s| s.passed).count();
    let total = scenarios.len();
    Ok(FlightSuiteReport {
        total,
        passed,
        failed: total.saturating_sub(passed),
        total_elapsed_ms: suite_start.elapsed().as_millis() as u64,
        scenarios,
    })
}

// [LAYER: UI]
//! CLI command dispatcher for `heav3ns-player` — Roleplay, Unique Chat & Emergent Behavior
//! Observatory for `HEAV3NS-CLIENT` wired to Modal `HEAV3NS-FLOW` & `HEAV3NS-MICRO`.

use crate::domain::errors::PlayerError;
use crate::domain::harness_types::RoleplayPosture;
use crate::domain::interfaces::{
    IFlowRoleplayGateway, ILivingWorldEnv, IMicroSpatialSubstrate, IPersonaSiloPool, IReplayLedger,
    IWorldChronicleBlackboard,
};
use crate::domain::native_types::RoleplayPencilDraft;
use crate::personas::factory::{CohortFactory, PersonaFactoryRegistry};
use crate::plumbing::roleplay_catalog::builtin_story_templates;
use crate::plumbing::world_atlas::plan_world_route;
use crate::ui::cli_format::{
    print_model_comparison_scorecard, print_persona_dossier, print_readable_scene_transcript,
};
use crate::ui::http_api::{build_router, ApiState};
use crate::ui::mcp_server::run_mcp_stdio_server;
use crate::ui::stdio_worker::run_stdio_worker;
use crate::{
    audit_binary_wal, build_flow_gateway, build_harness_stack, build_living_world, is_modal_url,
    run_default_flight_suite, run_preflight_doctor, spawn_cohort_preset, spawn_local_flow_silo,
    spawn_persona_cohort, verify_knc_social_wire, FlowGatewayConfig, HeavensServerRpRoomClient,
    ServerRpRoomConfig, ZoneContainmentPolicy, DEFAULT_FLOW_BINARY_PATH,
    DEFAULT_HEAV3NS_SERVER_URL, DEFAULT_MODAL_MODEL, RP_ROOM_MAX_SLOTS,
};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Instant;
use tokio::net::TcpListener;
use tokio::sync::Mutex;

pub async fn run_cli(args: Vec<String>) -> Result<i32, PlayerError> {
    let cmd = args.get(1).map(String::as_str).unwrap_or("--help");
    match cmd {
        "--help" | "-h" | "help" => {
            print_help();
            Ok(0)
        }
        "--version" | "-V" | "version" => {
            println!("heav3ns-player {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
        "doctor" => {
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/doctor".to_string());
            let report = run_preflight_doctor(&data_dir, build_flow_cfg(&args)).await?;
            println!("HEAV3NS-PLAYER Roleplay & Emergence Doctor (PD-01..PD-06):");
            for c in &report.checks {
                let mark = if c.passed { "PASS" } else { "FAIL" };
                println!("  [{mark}] {} — {} ({})", c.id, c.name, c.detail);
            }
            Ok(if report.all_passed { 0 } else { 1 })
        }
        "flight" => {
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/flight".to_string());
            let report = run_default_flight_suite(&data_dir, build_flow_cfg(&args)).await?;
            println!(
                "HEAV3NS-PLAYER Roleplay & Emergence Flight Suite: {}/{} PASSED in {} ms",
                report.passed, report.total, report.total_elapsed_ms
            );
            for s in &report.scenarios {
                let mark = if s.passed { "PASS" } else { "FAIL" };
                println!(
                    "  [{mark}] {} — {} ({} ms) | {}",
                    s.id, s.name, s.elapsed_ms, s.detail
                );
            }
            Ok(if report.failed == 0 { 0 } else { 1 })
        }
        "personas" => {
            let cfg = build_flow_cfg(&args);
            let registry = PersonaFactoryRegistry::with_builtin_heroes();
            let payload = serde_json::json!({
                "factories": registry.list_descriptors(&cfg.model),
                "cohort_presets": CohortFactory::list_presets(),
                "blueprints": registry.build_full_cast(&cfg.model),
            });
            println!(
                "{}",
                serde_json::to_string_pretty(&payload)
                    .map_err(|e| PlayerError::Validation(e.to_string()))?
            );
            Ok(0)
        }
        "stories" => {
            let stories = builtin_story_templates();
            println!(
                "{}",
                serde_json::to_string_pretty(&stories)
                    .map_err(|e| PlayerError::Validation(e.to_string()))?
            );
            Ok(0)
        }
        "modal-status" => {
            let client = build_flow_gateway(build_flow_cfg(&args))?;
            let status = client.gateway_status().await;
            println!(
                "{}",
                serde_json::to_string_pretty(&status)
                    .map_err(|e| PlayerError::Validation(e.to_string()))?
            );
            Ok(if status.healthy { 0 } else { 1 })
        }
        "modal-warmup" => {
            let cfg = build_flow_cfg(&args);
            println!(
                "Waking Modal HEAV3NS-FLOW gateway at {} (model={})...",
                cfg.base_url, cfg.model
            );
            let client = build_flow_gateway(cfg)?;
            let status = client.warmup_gateway().await?;
            println!(
                "{}",
                serde_json::to_string_pretty(&status)
                    .map_err(|e| PlayerError::Validation(e.to_string()))?
            );
            Ok(if status.healthy { 0 } else { 1 })
        }
        "demo" | "scene" => {
            let story = flag_value(&args, "--story")
                .unwrap_or_else(|| "tpl_courtyard_tea".to_string());
            let personas_raw = flag_value(&args, "--personas")
                .unwrap_or_else(|| "aisha,raven,eve".to_string());
            let models_raw = flag_value(&args, "--models").unwrap_or_default();
            let rounds: u32 = flag_value(&args, "--rounds")
                .and_then(|v| v.parse().ok())
                .unwrap_or(6);
            let posture = flag_value(&args, "--posture")
                .map(|s| parse_posture(&s))
                .unwrap_or(RoleplayPosture::RoleplayActive);
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/scene".to_string());
            let flow_cfg = build_flow_cfg(&args);
            let default_model = flow_cfg.model.clone();

            let hero_list: Vec<String> = personas_raw
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let model_list: Vec<String> = models_raw
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let specs: Vec<(String, Option<String>)> = hero_list
                .into_iter()
                .enumerate()
                .map(|(i, h)| (h, model_list.get(i).cloned()))
                .collect();

            let mut stack = build_harness_stack(&data_dir, posture, flow_cfg)?;
            let mut world = build_living_world("cli-scene", &story)?;
            if let Some(cohort_preset) = flag_value(&args, "--cohort") {
                let _ = spawn_cohort_preset(&mut world, &cohort_preset, &default_model, &model_list)?;
            } else {
                let _ = spawn_persona_cohort(&mut world, &specs, &default_model)?;
            }
            if let Some(prompt) = flag_value(&args, "--say") {
                world.inject_human_chat("Traveler", &prompt);
            }

            let summary = stack
                .harness
                .run_social_scene(&mut world, rounds, 6, 1.0 / 60.0)
                .await?;
            if args.iter().any(|a| a == "--transcript") {
                print_readable_scene_transcript(&summary);
            } else {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&summary)
                        .map_err(|e| PlayerError::Validation(e.to_string()))?
                );
            }
            Ok(0)
        }
        "populate-room" => {
            let server_url = flag_value(&args, "--server-url")
                .unwrap_or_else(|| DEFAULT_HEAV3NS_SERVER_URL.to_string());
            let existing_room_id = flag_value(&args, "--room-id");
            let story_key = flag_value(&args, "--story")
                .unwrap_or_else(|| "tpl_velder_shadows".to_string());
            let cohort_preset = flag_value(&args, "--cohort")
                .unwrap_or_else(|| "velder_mystery_salon".to_string());
            let models_raw = flag_value(&args, "--models").unwrap_or_default();
            let rounds: u32 = flag_value(&args, "--rounds")
                .and_then(|v| v.parse().ok())
                .unwrap_or(6);
            let leave_on_exit = args.iter().any(|a| a == "--leave-on-exit");
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/rp-room".to_string());

            let flow_cfg = build_flow_cfg(&args);
            let default_model = flow_cfg.model.clone();
            let model_list: Vec<String> = models_raw
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();

            let mut stack =
                build_harness_stack(&data_dir, RoleplayPosture::RoleplayActive, flow_cfg)?;
            stack
                .harness
                .set_zone_policy(ZoneContainmentPolicy::RpRoomSlotOnly);
            let mut world = build_living_world("rp-room-pop", &story_key)?;
            let mut cast =
                spawn_cohort_preset(&mut world, &cohort_preset, &default_model, &model_list)?;
            cast.truncate(RP_ROOM_MAX_SLOTS);

            let story = crate::plumbing::roleplay_catalog::find_story_template(&story_key);
            let rp_client = HeavensServerRpRoomClient::new(ServerRpRoomConfig {
                base_url: server_url,
                zone_policy: ZoneContainmentPolicy::RpRoomSlotOnly,
                timeout_ms: 4_000,
            })?;
            let mut report = rp_client
                .populate_rp_room_with_personas(&cast, &story, existing_room_id.as_deref())
                .await?;

            let summary = stack
                .harness
                .run_social_scene(&mut world, rounds, 4, 1.0 / 60.0)
                .await?;
            for msg in &summary.emergence.transcript {
                if msg.channel == crate::domain::persona_types::ChatChannelKind::PrivateWhisper {
                    continue; // Never leak private whispers to public room chronicle!
                }
                if let Some(sess) = report
                    .populated_slots
                    .iter()
                    .find(|s| s.persona_id == msg.speaker_id)
                {
                    let kind = match msg.channel {
                        crate::domain::persona_types::ChatChannelKind::FateDice => "dice",
                        crate::domain::persona_types::ChatChannelKind::StoryChoice => "choice",
                        crate::domain::persona_types::ChatChannelKind::SystemNarration => "narration",
                        _ => "dialogue",
                    };
                    if rp_client
                        .append_rp_chronicle(
                            &sess.bearer_token,
                            &report.room.room_id,
                            &msg.speaker_name,
                            kind,
                            &msg.text,
                        )
                        .await
                        .is_ok()
                    {
                        report.chronicles_posted += 1;
                    }
                }
            }
            if leave_on_exit {
                for sess in &report.populated_slots {
                    let _ = rp_client
                        .leave_rp_room(&sess.bearer_token, &report.room.room_id)
                        .await;
                }
            }
            if args.iter().any(|a| a == "--transcript") {
                println!(
                    "Populated RP Room {} ({}) on {} [policy={:?}] — {} slots occupied, {} chronicle entries posted",
                    report.room.room_code,
                    report.room.room_id,
                    report.server_url,
                    report.zone_policy,
                    report.populated_slots.len(),
                    report.chronicles_posted
                );
                print_readable_scene_transcript(&summary);
            } else {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report)
                        .map_err(|e| PlayerError::Validation(e.to_string()))?
                );
            }
            Ok(0)
        }
        "preview" => {
            let hero = flag_value(&args, "--hero").unwrap_or_else(|| "aisha".to_string());
            let world_key =
                flag_value(&args, "--world").unwrap_or_else(|| "ruben_village".to_string());
            let say = flag_value(&args, "--say").unwrap_or_else(|| {
                "Look at how the twilight lanterns ripple across the plaza stones!".to_string()
            });
            let pose = flag_value(&args, "--pose").unwrap_or_else(|| "stargaze".to_string());
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/preview".to_string());
            let mut stack = build_harness_stack(
                &data_dir,
                RoleplayPosture::RoleplayActive,
                build_flow_cfg(&args),
            )?;
            let persona = stack.harness.resolve_persona(&format!("persona_{hero}"), &hero);
            let rep = stack.harness.preview_roleplay_draft(
                &persona,
                &world_key,
                &RoleplayPencilDraft {
                    persona_id: persona.persona_id.clone(),
                    say: Some(say),
                    emote_action: None,
                    whisper_to: None,
                    whisper_text: None,
                    pose_id: Some(pose),
                    move_x: 1,
                    walk_ticks: 12,
                },
                &[],
                1.0 / 60.0,
            )?;
            println!(
                "{}",
                serde_json::to_string_pretty(&rep)
                    .map_err(|e| PlayerError::Validation(e.to_string()))?
            );
            Ok(if rep.safe_to_speak { 0 } else { 1 })
        }
        "legion" => {
            let hero = flag_value(&args, "--hero").unwrap_or_else(|| "aisha".to_string());
            let story = flag_value(&args, "--story")
                .unwrap_or_else(|| "tpl_velder_shadows".to_string());
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/legion".to_string());
            let cfg = build_flow_cfg(&args);
            let default_model = cfg.model.clone();
            let mut stack = build_harness_stack(&data_dir, RoleplayPosture::RoleplayActive, cfg)?;
            let mut world = build_living_world("cli-legion", &story)?;
            let spawned = spawn_persona_cohort(
                &mut world,
                &[(hero, None), ("raven".to_string(), None)],
                &default_model,
            )?;
            let obs = world.observe_as(&spawned[0].persona_id)?;
            let brief = stack.harness.consult_social_legion(&obs)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&brief)
                    .map_err(|e| PlayerError::Validation(e.to_string()))?
            );
            Ok(0)
        }
        "route" => {
            let from = flag_value(&args, "--from").unwrap_or_else(|| "ruben_village".to_string());
            let to = flag_value(&args, "--to").unwrap_or_else(|| "hamel_village".to_string());
            let plan = plan_world_route(&from, &to);
            println!(
                "{}",
                serde_json::to_string_pretty(&plan)
                    .map_err(|e| PlayerError::Validation(e.to_string()))?
            );
            Ok(if plan.reachable { 0 } else { 1 })
        }
        "knc-check" => {
            let rep = verify_knc_social_wire()?;
            println!(
                "{}",
                serde_json::to_string_pretty(&rep)
                    .map_err(|e| PlayerError::Validation(e.to_string()))?
            );
            Ok(if rep.all_checks_passed { 0 } else { 1 })
        }
        "silos" => {
            let story = flag_value(&args, "--story")
                .unwrap_or_else(|| "tpl_velder_shadows".to_string());
            let rounds: u32 = flag_value(&args, "--rounds")
                .and_then(|v| v.parse().ok())
                .unwrap_or(4);
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/silos-cli".to_string());
            let flow_cfg = build_flow_cfg(&args);
            let default_model = flow_cfg.model.clone();
            let mut stack =
                build_harness_stack(&data_dir, RoleplayPosture::RoleplayActive, flow_cfg)?;
            let mut world = build_living_world("cli-silos", &story)?;
            let _ = spawn_cohort_preset(
                &mut world,
                "velder_mystery_salon",
                &default_model,
                &["claude-sonnet-4".to_string()],
            )?;
            let _ = stack
                .harness
                .run_social_scene(&mut world, rounds, 4, 1.0 / 60.0)
                .await?;
            let audit = stack.harness.verify_silo_isolation();
            println!(
                "{}",
                serde_json::to_string_pretty(&audit)
                    .map_err(|e| PlayerError::Validation(e.to_string()))?
            );
            Ok(if audit.all_chains_verified && audit.zero_cross_persona_leakage {
                0
            } else {
                1
            })
        }
        "dossier" => {
            let target_hero = flag_value(&args, "--persona")
                .or_else(|| flag_value(&args, "--hero"))
                .unwrap_or_else(|| "aisha".to_string());
            let story = flag_value(&args, "--story")
                .unwrap_or_else(|| "tpl_velder_shadows".to_string());
            let rounds: u32 = flag_value(&args, "--rounds")
                .and_then(|v| v.parse().ok())
                .unwrap_or(8);
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/dossier-cli".to_string());
            let flow_cfg = build_flow_cfg(&args);
            let default_model = flow_cfg.model.clone();
            let mut stack =
                build_harness_stack(&data_dir, RoleplayPosture::RoleplayActive, flow_cfg)?;
            let mut world = build_living_world("cli-dossier", &story)?;
            let cast = spawn_cohort_preset(
                &mut world,
                "velder_mystery_salon",
                &default_model,
                &["claude-sonnet-4".to_string(), "gpt-4o".to_string()],
            )?;
            let _ = stack
                .harness
                .run_social_scene(&mut world, rounds, 4, 1.0 / 60.0)
                .await?;
            let chosen = cast
                .iter()
                .find(|p| {
                    p.hero_id.eq_ignore_ascii_case(&target_hero)
                        || p.persona_id.eq_ignore_ascii_case(&target_hero)
                        || p.display_name.eq_ignore_ascii_case(&target_hero)
                })
                .unwrap_or(&cast[0]);
            let (summary, memories) = stack.harness.inspect_character_silo(&chosen.persona_id)?;
            print_persona_dossier(chosen, &summary, &memories);
            Ok(0)
        }
        "compare" => {
            let story = flag_value(&args, "--story")
                .unwrap_or_else(|| "tpl_hamel_fountain".to_string());
            let models_raw = flag_value(&args, "--models")
                .unwrap_or_else(|| "claude-sonnet-4".to_string());
            let rounds: u32 = flag_value(&args, "--rounds")
                .and_then(|v| v.parse().ok())
                .unwrap_or(8);
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/compare-cli".to_string());
            let flow_cfg = build_flow_cfg(&args);
            let default_model = flow_cfg.model.clone();
            let contrast: Vec<String> = models_raw
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let mut stack =
                build_harness_stack(&data_dir, RoleplayPosture::RoleplayActive, flow_cfg)?;
            let mut world = build_living_world("cli-compare", &story)?;
            let _ = spawn_cohort_preset(
                &mut world,
                "model_mirror_experiment",
                &default_model,
                &contrast,
            )?;
            let summary = stack
                .harness
                .run_social_scene(&mut world, rounds, 4, 1.0 / 60.0)
                .await?;
            print_model_comparison_scorecard(&summary);
            Ok(0)
        }
        "phases" => {
            let story = flag_value(&args, "--story")
                .unwrap_or_else(|| "tpl_velder_shadows".to_string());
            let rounds: u32 = flag_value(&args, "--rounds")
                .and_then(|v| v.parse().ok())
                .unwrap_or(6);
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/phases-cli".to_string());
            let flow_cfg = build_flow_cfg(&args);
            let default_model = flow_cfg.model.clone();
            let mut stack =
                build_harness_stack(&data_dir, RoleplayPosture::RoleplayActive, flow_cfg)?;
            let mut world = build_living_world("cli-phases", &story)?;
            let _ = spawn_cohort_preset(
                &mut world,
                "velder_mystery_salon",
                &default_model,
                &["claude-sonnet-4".to_string()],
            )?;
            let _ = stack
                .harness
                .run_social_scene(&mut world, rounds, 4, 1.0 / 60.0)
                .await?;
            let plan = stack.harness.narrative_phase_plan();
            let audit = stack.harness.verify_silo_isolation();
            let payload = serde_json::json!({
                "phase_plan": plan,
                "silo_audit": {
                    "total_silos": audit.total_silos,
                    "all_chains_verified": audit.all_chains_verified,
                    "all_shard_pools_verified": audit.all_shard_pools_verified,
                    "zero_cross_persona_leakage": audit.zero_cross_persona_leakage,
                    "total_archive_batches": audit.total_archive_batches,
                }
            });
            println!(
                "{}",
                serde_json::to_string_pretty(&payload)
                    .map_err(|e| PlayerError::Validation(e.to_string()))?
            );
            Ok(if audit.all_chains_verified
                && audit.all_shard_pools_verified
                && audit.zero_cross_persona_leakage
            {
                0
            } else {
                1
            })
        }
        "bench" => {
            let scenes: usize = flag_value(&args, "--scenes")
                .and_then(|v| v.parse().ok())
                .unwrap_or(4);
            let rounds: u32 = flag_value(&args, "--rounds")
                .and_then(|v| v.parse().ok())
                .unwrap_or(6);
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/bench".to_string());
            let flow_cfg = build_flow_cfg(&args);
            let default_model = flow_cfg.model.clone();

            let t0 = Instant::now();
            let mut total_ticks = 0u64;
            let mut total_msgs = 0usize;
            let mut sum_emergence = 0.0f32;
            let mut sum_avg_us = 0.0f64;
            let mut max_p99_us = 0u64;
            let story_ids = [
                "tpl_courtyard_tea",
                "tpl_velder_shadows",
                "tpl_hamel_stargaze",
                "tpl_hope_bridge",
            ];

            let mut stack =
                build_harness_stack(&data_dir, RoleplayPosture::RoleplayActive, flow_cfg)?;
            for i in 0..scenes {
                let mut world =
                    build_living_world(&format!("bench-{i}"), story_ids[i % story_ids.len()])?;
                let _ = spawn_persona_cohort(
                    &mut world,
                    &[
                        ("aisha".into(), Some(default_model.clone())),
                        ("raven".into(), Some("claude-sonnet-4".into())),
                        ("eve".into(), Some(default_model.clone())),
                        ("elesis".into(), Some("gpt-4o".into())),
                    ],
                    &default_model,
                )?;
                let sum = stack
                    .harness
                    .run_social_scene(&mut world, rounds, 6, 1.0 / 60.0)
                    .await?;
                total_ticks += sum.total_ticks;
                total_msgs += sum.emergence.total_messages;
                sum_emergence += sum.emergence.emergence_index;
                sum_avg_us += sum.avg_reflex_latency_us;
                max_p99_us = max_p99_us.max(sum.p99_reflex_latency_us);
            }
            let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
            let tps = if elapsed_ms > 0.0 {
                (total_ticks as f64) / (elapsed_ms / 1000.0)
            } else {
                0.0
            };
            println!(
                "HEAV3NS-PLAYER Emergence Bench: scenes={scenes} total_ticks={total_ticks} msgs={total_msgs} avg_emergence={:.3} elapsed={elapsed_ms:.2}ms throughput={tps:.0} ticks/s avg_reflex={:.2}us max_p99={max_p99_us}us wal_frames={}",
                sum_emergence / (scenes.max(1) as f32),
                sum_avg_us / (scenes.max(1) as f64),
                stack.ledger.frame_count()
            );
            Ok(0)
        }
        "mcp" => {
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/mcp".to_string());
            let posture = flag_value(&args, "--posture")
                .map(|s| parse_posture(&s))
                .unwrap_or(RoleplayPosture::RoleplayActive);
            let mut stack = build_harness_stack(&data_dir, posture, build_flow_cfg(&args))?;
            run_mcp_stdio_server(&mut stack.harness).await?;
            Ok(0)
        }
        "serve" => {
            let addr = flag_value(&args, "--addr").unwrap_or_else(|| "127.0.0.1:8095".to_string());
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/live".to_string());
            let posture = flag_value(&args, "--posture")
                .map(|s| parse_posture(&s))
                .unwrap_or(RoleplayPosture::RoleplayActive);
            let mut flow_cfg = build_flow_cfg(&args);

            let mut spawned_flow = None;
            if args.iter().any(|a| a == "--spawn-flow") {
                let flow_addr = flag_value(&args, "--flow-addr")
                    .unwrap_or_else(|| "127.0.0.1:8090".to_string());
                let flow_data = format!("{data_dir}/flow-silo");
                let child =
                    spawn_local_flow_silo(&flow_cfg.binary_path, &flow_addr, &flow_data)?;
                flow_cfg.base_url = format!("http://{flow_addr}");
                spawned_flow = Some(child);
                println!("Spawned local HEAV3NS-FLOW LLM silo at {}", flow_cfg.base_url);
            }

            let flow_endpoint = flow_cfg.base_url.clone();
            let flow_model = flow_cfg.model.clone();
            let stack = build_harness_stack(&data_dir, posture, flow_cfg)?;

            if args.iter().any(|a| a == "--warmup-modal") {
                println!("Warming Modal HEAV3NS-FLOW endpoint {flow_endpoint}...");
                let st = stack.flow.warmup_gateway().await?;
                println!(
                    "  Modal warmup complete: healthy={} ready={} models={} shards={} kv_cache={}",
                    st.healthy, st.ready, st.models_count, st.shards_count, st.kv_cache_available
                );
            }

            let router = build_router(ApiState {
                harness: Arc::new(Mutex::new(stack.harness)),
                flow: Arc::clone(&stack.flow) as Arc<dyn IFlowRoleplayGateway>,
                micro: Arc::clone(&stack.micro) as Arc<dyn IMicroSpatialSubstrate>,
                silos: Arc::clone(&stack.silos) as Arc<dyn IPersonaSiloPool>,
                chronicle: Arc::clone(&stack.chronicle) as Arc<dyn IWorldChronicleBlackboard>,
                refresh_in_flight: Arc::new(AtomicBool::new(false)),
            });
            let listener = TcpListener::bind(&addr)
                .await
                .map_err(|e| PlayerError::StorageIo(format!("bind {addr} failed: {e}")))?;
            println!("HEAV3NS-PLAYER Roleplay & Emergence Control Plane listening on http://{addr}");
            println!(
                "  Primary AI Gateway : {flow_endpoint} (modal={}, model={flow_model})",
                is_modal_url(&flow_endpoint)
            );
            println!("  Live Client Bridge : node bridge/heav3ns-player-bridge.mjs --player-url http://{addr} --persona aisha --vision-hz 0.5 --hud");
            axum::serve(listener, router)
                .with_graceful_shutdown(shutdown_signal())
                .await
                .map_err(|e| PlayerError::StorageIo(format!("serve error: {e}")))?;

            if let Some(mut child) = spawned_flow {
                let _ = child.kill();
                let _ = child.wait();
            }
            Ok(0)
        }
        "stdio" => {
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data/stdio".to_string());
            let posture = flag_value(&args, "--posture")
                .map(|s| parse_posture(&s))
                .unwrap_or(RoleplayPosture::RoleplayActive);
            let mut stack = build_harness_stack(&data_dir, posture, build_flow_cfg(&args))?;
            run_stdio_worker(&mut stack.harness).await?;
            Ok(0)
        }
        "audit" => {
            let data_dir = flag_value(&args, "--data-dir")
                .unwrap_or_else(|| ".heav3ns-player-data".to_string());
            let (json_count, frame_count, valid_bytes, dropped_tail_bytes, clean) =
                audit_binary_wal(&data_dir)?;
            println!(
                "HEAV3NS-PLAYER Binary Storage Audit ({data_dir}): plain_json_files={json_count} wal_frames={frame_count} valid_bytes={valid_bytes} dropped_tail_bytes={dropped_tail_bytes} clean={clean}"
            );
            Ok(if json_count == 0 { 0 } else { 1 })
        }
        "bridge-info" => {
            println!("HEAV3NS-PLAYER — Emergent Roleplay & Living World Inhabitation Quickstart:");
            println!("  1. Point at your Modal HEAV3NS-FLOW gateway:");
            println!("     export HEAV3NS_FLOW_MODAL_URL=\"https://<workspace>--heav3ns-flow-muse-glimmer-rtx-pro-6000-museglimmersidecar-serve-heav3ns-gateway.modal.run\"");
            println!("     export MUSE_GLIMMER_MODEL=\"{DEFAULT_MODAL_MODEL}\"");
            println!("  2. Wake Modal RTX PRO 6000 snapshot:");
            println!("     cargo run -- modal-warmup");
            println!("  3. Start HEAV3NS-CLIENT web dev server (port 5178):");
            println!("     npm --prefix \"/Users/bozoegg/Downloads/HEAV3NS-GAME/HEAV3NS-CLIENT-main/web\" run dev");
            println!("  4. Start HEAV3NS-PLAYER Roleplay Control Plane:");
            println!("     cargo run -- serve --addr 127.0.0.1:8095 --posture roleplay_active --warmup-modal");
            println!("     # Or local silo fallback: --spawn-flow (uses {DEFAULT_FLOW_BINARY_PATH})");
            println!("  5. Attach live Persona + Chat + Vision + Cockpit HUD bridge:");
            println!("     node bridge/heav3ns-player-bridge.mjs --cdp-port 9222 --player-url http://127.0.0.1:8095 --persona aisha --hz 20 --vision-hz 0.5 --hud");
            Ok(0)
        }
        other => Err(PlayerError::Validation(format!(
            "Unknown command '{other}'. Run `heav3ns-player --help`."
        ))),
    }
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    args.windows(2)
        .find(|w| w[0] == flag)
        .map(|w| w[1].clone())
}

fn build_flow_cfg(args: &[String]) -> FlowGatewayConfig {
    let mut cfg = FlowGatewayConfig::default();
    if let Some(url) = flag_value(args, "--modal-url").or_else(|| flag_value(args, "--flow-url")) {
        cfg.base_url = url.trim_end_matches('/').to_string();
        if is_modal_url(&cfg.base_url) {
            cfg.timeout_ms = cfg.timeout_ms.max(4_500);
        }
    }
    if let Some(model) = flag_value(args, "--model") {
        cfg.model = model;
    }
    if let Some(effort) = flag_value(args, "--reasoning-effort") {
        cfg.reasoning_effort = effort;
    }
    if let Some(key) = flag_value(args, "--api-key") {
        cfg.api_key = Some(key);
    }
    if let Some(mk) = flag_value(args, "--modal-key") {
        cfg.modal_key = Some(mk);
    }
    if let Some(ms) = flag_value(args, "--modal-secret") {
        cfg.modal_secret = Some(ms);
    }
    if let Some(bin) = flag_value(args, "--flow-bin") {
        cfg.binary_path = PathBuf::from(bin);
    }
    if args.iter().any(|a| a == "--strict-flow") {
        cfg.offline_fallback = false;
    }
    cfg
}

fn parse_posture(s: &str) -> RoleplayPosture {
    match s.trim().to_ascii_lowercase().as_str() {
        "observe" | "observe_only" => RoleplayPosture::ObserveOnly,
        "draft" | "whisper_draft" => RoleplayPosture::WhisperDraft,
        "wander" | "emote_and_wander" => RoleplayPosture::EmoteAndWander,
        "autonomous" | "world_autonomous" => RoleplayPosture::WorldAutonomous,
        _ => RoleplayPosture::RoleplayActive,
    }
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

fn print_help() {
    println!(
        "HEAV3NS-PLAYER v{} — Emergent Roleplay, Persona & Living World Inhabitation Harness for HEAV3NS-CLIENT\n\
         Primary AI Gateway: Modal HEAV3NS-FLOW (default model: {DEFAULT_MODAL_MODEL})\n\
         Methodologies     : HEAV3NS-MICRO (4-Scout Social Legion, Pencil Preview, CUA Settlement, SHA-256 Rewind, Hysteresis KV, Native MCP)\n\n\
         USAGE:\n\
           heav3ns-player doctor [--modal-url <https://...modal.run>]\n\
           heav3ns-player flight [--data-dir <path>] [--modal-url <url>]\n\
           heav3ns-player scene [--story tpl_courtyard_tea] [--cohort velder_mystery_salon|model_mirror_experiment|hearthfire_storytellers|all_eight_festival] [--personas aisha,raven,eve] [--models m1,m2,m3] [--rounds 6] [--say \"...\"] [--transcript]\n\
           heav3ns-player populate-room [--server-url http://127.0.0.1:8080] [--room-id <id>] [--story tpl_velder_shadows] [--cohort velder_mystery_salon] [--models m1,m2] [--rounds 6] [--leave-on-exit] [--transcript]\n\
           heav3ns-player dossier [--persona aisha|raven|eve|elesis] [--story tpl_velder_shadows] [--rounds 8]\n\
           heav3ns-player compare [--models claude-sonnet-4] [--story tpl_hamel_fountain] [--rounds 8]\n\
           heav3ns-player personas | stories | silos | phases [--story tpl_velder_shadows] [--rounds 6]\n\
           heav3ns-player preview [--hero aisha] [--world ruben_village] [--say \"...\"] [--pose stargaze]\n\
           heav3ns-player legion [--hero aisha] [--story tpl_velder_shadows]\n\
           heav3ns-player route --from ruben_village --to hamel_village\n\
           heav3ns-player knc-check\n\
           heav3ns-player modal-status | modal-warmup [--modal-url <url>]\n\
           heav3ns-player bench [--scenes 4] [--rounds 6]\n\
           heav3ns-player serve [--addr 127.0.0.1:8095] [--modal-url <url>] [--warmup-modal] [--spawn-flow]\n\
           heav3ns-player mcp | stdio [--modal-url <url>]\n\
           heav3ns-player audit [--data-dir <path>]\n\
           heav3ns-player bridge-info",
        env!("CARGO_PKG_VERSION")
    );
}

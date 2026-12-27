// [LAYER: UI]
//! Live RP-Room Populator, Psychological Dossier, Model Scorecard & Unified Observatory Status
//! CLI Companions (`< 260` lines, Tier-1 clean, 0 `.unwrap()`).

use crate::domain::errors::PlayerError;
use crate::domain::harness_types::RoleplayPosture;
use crate::domain::persona_types::ChatChannelKind;
use crate::personas::factory::{CohortFactory, PersonaFactoryRegistry};
use crate::plumbing::roleplay_catalog::find_story_template;
use crate::ui::cli_format::{
    print_model_comparison_scorecard, print_persona_dossier, print_readable_scene_transcript,
};
use crate::{
    audit_binary_wal, build_flow_gateway, build_harness_stack, build_living_world, is_modal_url,
    spawn_cohort_preset, FlowGatewayConfig, HeavensServerRpRoomClient, ServerRpRoomConfig,
    ZoneContainmentPolicy, DEFAULT_HEAV3NS_SERVER_URL, RP_ROOM_MAX_SLOTS,
};

pub(crate) async fn run_populate_room_cmd(
    args: &[String],
    flow_cfg: FlowGatewayConfig,
    flag_val: fn(&[String], &str) -> Option<String>,
) -> Result<i32, PlayerError> {
    let server_url = flag_val(args, "--server-url")
        .unwrap_or_else(|| DEFAULT_HEAV3NS_SERVER_URL.to_string());
    let existing_room_id = flag_val(args, "--room-id");
    let story_key =
        flag_val(args, "--story").unwrap_or_else(|| "tpl_velder_shadows".to_string());
    let cohort_preset =
        flag_val(args, "--cohort").unwrap_or_else(|| "velder_mystery_salon".to_string());
    let models_raw = flag_val(args, "--models").unwrap_or_default();
    let rounds: u32 = flag_val(args, "--rounds")
        .and_then(|v| v.parse().ok())
        .unwrap_or(6);
    let leave_on_exit = args.iter().any(|a| a == "--leave-on-exit");
    let data_dir = flag_val(args, "--data-dir")
        .unwrap_or_else(|| ".heav3ns-player-data/rp-room".to_string());

    let default_model = flow_cfg.model.clone();
    let model_list: Vec<String> = models_raw
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let mut stack = build_harness_stack(&data_dir, RoleplayPosture::RoleplayActive, flow_cfg)?;
    stack
        .harness
        .set_zone_policy(ZoneContainmentPolicy::RpRoomSlotOnly);
    let mut world = build_living_world("rp-room-pop", &story_key)?;
    let mut cast = spawn_cohort_preset(&mut world, &cohort_preset, &default_model, &model_list)?;
    cast.truncate(RP_ROOM_MAX_SLOTS);

    let story = find_story_template(&story_key);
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
        if msg.channel == ChatChannelKind::PrivateWhisper {
            continue;
        }
        if let Some(sess) = report
            .populated_slots
            .iter()
            .find(|s| s.persona_id == msg.speaker_id)
        {
            let kind = match msg.channel {
                ChatChannelKind::FateDice => "dice",
                ChatChannelKind::StoryChoice => "choice",
                ChatChannelKind::SystemNarration => "narration",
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

/// Automatically selects a cohort preset that contains `target_hero` when `--cohort` is omitted.
pub(crate) fn auto_cohort_for_hero(target_hero: &str) -> &'static str {
    match target_hero.trim().to_ascii_lowercase().as_str() {
        "rena" | "chung" | "ara" | "elsword" | "persona_rena" | "persona_chung"
        | "persona_ara" | "persona_elsword" => "hearthfire_storytellers",
        "aisha" | "raven" | "eve" | "elesis" | "persona_aisha" | "persona_raven"
        | "persona_eve" | "persona_elesis" => "velder_mystery_salon",
        _ => "all_eight_festival",
    }
}

pub(crate) async fn run_dossier_cmd(
    args: &[String],
    flow_cfg: FlowGatewayConfig,
    flag_val: fn(&[String], &str) -> Option<String>,
) -> Result<i32, PlayerError> {
    let target_hero = flag_val(args, "--persona")
        .or_else(|| flag_val(args, "--hero"))
        .unwrap_or_else(|| "aisha".to_string());
    let cohort_preset = flag_val(args, "--cohort")
        .unwrap_or_else(|| auto_cohort_for_hero(&target_hero).to_string());
    let story = flag_val(args, "--story").unwrap_or_else(|| {
        if cohort_preset == "hearthfire_storytellers" {
            "tpl_courtyard_tea".to_string()
        } else {
            "tpl_velder_shadows".to_string()
        }
    });
    let rounds: u32 = flag_val(args, "--rounds")
        .and_then(|v| v.parse().ok())
        .unwrap_or(8);
    let data_dir = flag_val(args, "--data-dir")
        .unwrap_or_else(|| ".heav3ns-player-data/dossier-cli".to_string());
    let default_model = flow_cfg.model.clone();
    let mut stack = build_harness_stack(&data_dir, RoleplayPosture::RoleplayActive, flow_cfg)?;
    let mut world = build_living_world("cli-dossier", &story)?;
    let cast = spawn_cohort_preset(
        &mut world,
        &cohort_preset,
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

pub(crate) async fn run_compare_cmd(
    args: &[String],
    flow_cfg: FlowGatewayConfig,
    flag_val: fn(&[String], &str) -> Option<String>,
) -> Result<i32, PlayerError> {
    let story = flag_val(args, "--story").unwrap_or_else(|| "tpl_hamel_fountain".to_string());
    let models_raw =
        flag_val(args, "--models").unwrap_or_else(|| "claude-sonnet-4".to_string());
    let rounds: u32 = flag_val(args, "--rounds")
        .and_then(|v| v.parse().ok())
        .unwrap_or(8);
    let data_dir = flag_val(args, "--data-dir")
        .unwrap_or_else(|| ".heav3ns-player-data/compare-cli".to_string());
    let default_model = flow_cfg.model.clone();
    let contrast: Vec<String> = models_raw
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();
    let mut stack = build_harness_stack(&data_dir, RoleplayPosture::RoleplayActive, flow_cfg)?;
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

/// Prints a unified at-a-glance observatory dashboard (`heav3ns-player status`).
pub(crate) async fn run_status_cmd(
    args: &[String],
    flow_cfg: FlowGatewayConfig,
    flag_val: fn(&[String], &str) -> Option<String>,
) -> Result<i32, PlayerError> {
    let data_dir = flag_val(args, "--data-dir")
        .unwrap_or_else(|| ".heav3ns-player-data".to_string());
    let registry = PersonaFactoryRegistry::with_builtin_heroes();
    let cohorts = CohortFactory::list_presets();
    let gateway_url = flow_cfg.base_url.clone();
    let model = flow_cfg.model.clone();
    let modal = is_modal_url(&gateway_url);
    let client = build_flow_gateway(flow_cfg)?;
    let reachable = client.health_check().await;
    let (json_count, frame_count, valid_bytes, dropped_tail, clean) =
        audit_binary_wal(&data_dir).unwrap_or((0, 0, 0, 0, true));

    println!("=== HEAV3NS-PLAYER OBSERVATORY STATUS (v{}) ===", env!("CARGO_PKG_VERSION"));
    println!(
        "  AI Gateway : {} ({}) | model={model} | reachable={reachable}",
        gateway_url,
        if modal { "Modal GPU" } else { "Local / Offline-Fallback" }
    );
    println!(
        "  Cast & DNA : {} built-in hero factories | {} cohort presets | default_policy=RpRoomSlotOnly",
        registry.len(),
        cohorts.len()
    );
    println!(
        "  Storage    : {} | plain_json={json_count} | wal_frames={frame_count} | valid_bytes={valid_bytes} | dropped_tail={dropped_tail} | clean={clean}",
        data_dir
    );
    println!("  Quickstart :");
    println!("    heav3ns-player scene --cohort velder_mystery_salon --rounds 6 --transcript");
    println!("    heav3ns-player dossier --persona rena --rounds 6");
    println!("    heav3ns-player compare --models claude-sonnet-4 --rounds 8");
    Ok(if json_count == 0 { 0 } else { 1 })
}

/// Suggests the closest known CLI command using Levenshtein distance (`<= 3` edits).
pub(crate) fn suggest_similar_command(input: &str) -> Option<&'static str> {
    const COMMANDS: &[&str] = &[
        "status",
        "doctor",
        "flight",
        "scene",
        "demo",
        "populate-room",
        "dossier",
        "compare",
        "routes",
        "personas",
        "stories",
        "silos",
        "phases",
        "preview",
        "legion",
        "route",
        "knc-check",
        "modal-status",
        "modal-warmup",
        "bench",
        "serve",
        "mcp",
        "stdio",
        "audit",
        "bridge-info",
    ];
    let q = input.trim().to_ascii_lowercase();
    COMMANDS
        .iter()
        .map(|&cmd| (cmd, edit_distance(&q, cmd)))
        .filter(|(_, d)| *d <= 3)
        .min_by_key(|(_, d)| *d)
        .map(|(cmd, _)| cmd)
}

fn edit_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b_chars.len()).collect();
    let mut curr = vec![0usize; b_chars.len() + 1];
    for (i, &ca) in a_chars.iter().enumerate() {
        curr[0] = i + 1;
        for (j, &cb) in b_chars.iter().enumerate() {
            let cost = usize::from(ca != cb);
            curr[j + 1] = (prev[j + 1] + 1).min(curr[j] + 1).min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[b_chars.len()]
}

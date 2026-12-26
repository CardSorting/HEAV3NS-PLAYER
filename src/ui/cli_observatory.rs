// [LAYER: UI]
//! Live RP-Room Populator & Observatory CLI Companion (`< 120` lines, Tier-1 clean, 0 `.unwrap()`).

use crate::domain::errors::PlayerError;
use crate::domain::harness_types::RoleplayPosture;
use crate::domain::persona_types::ChatChannelKind;
use crate::plumbing::roleplay_catalog::find_story_template;
use crate::ui::cli_format::print_readable_scene_transcript;
use crate::{
    build_harness_stack, build_living_world, spawn_cohort_preset, FlowGatewayConfig,
    HeavensServerRpRoomClient, ServerRpRoomConfig, ZoneContainmentPolicy,
    DEFAULT_HEAV3NS_SERVER_URL, RP_ROOM_MAX_SLOTS,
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

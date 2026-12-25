// [LAYER: UI]
//! Multiplexed JSONL Stdio Worker for Roleplay & Emergence external orchestration.

use crate::core::harness_orchestrator::PlayerHarness;
use crate::domain::action_types::SpatialUiRequest;
use crate::domain::errors::PlayerError;
use crate::domain::harness_types::RoleplayPosture;
use crate::domain::observation_types::WorldObservation;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader};

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum StdioCommand {
    Ping,
    State,
    SetPosture {
        posture: RoleplayPosture,
    },
    SetOverride {
        active: bool,
    },
    Tick {
        observation: WorldObservation,
        #[serde(default = "default_dt")]
        dt: f32,
        #[serde(default)]
        force_roleplay_refresh: bool,
    },
    SpatialUi {
        observation: WorldObservation,
        request: SpatialUiRequest,
    },
    Rewind {
        observation: WorldObservation,
        label: String,
    },
}

fn default_dt() -> f32 {
    1.0 / 60.0
}

pub async fn run_stdio_worker(harness: &mut PlayerHarness) -> Result<(), PlayerError> {
    let stdin = BufReader::new(io::stdin());
    let mut lines = stdin.lines();
    let mut stdout = io::stdout();

    while let Some(line) = lines
        .next_line()
        .await
        .map_err(|e| PlayerError::StorageIo(format!("stdio read error: {e}")))?
    {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let resp: Value = match serde_json::from_str::<StdioCommand>(trimmed) {
            Ok(StdioCommand::Ping) => json!({ "ok": true, "pong": true }),
            Ok(StdioCommand::State) => json!({
                "ok": true,
                "posture": harness.posture(),
                "human_override_latched": harness.is_human_override_latched(),
                "directive": harness.current_directive(),
                "ticks_processed": harness.counters().ticks_processed,
            }),
            Ok(StdioCommand::SetPosture { posture }) => {
                harness.set_posture(posture);
                json!({ "ok": true, "posture": harness.posture() })
            }
            Ok(StdioCommand::SetOverride { active }) => {
                harness.set_human_override(active);
                json!({ "ok": true, "human_override_latched": harness.is_human_override_latched() })
            }
            Ok(StdioCommand::Tick {
                observation,
                dt,
                force_roleplay_refresh,
            }) => match harness
                .process_observation(&observation, dt, force_roleplay_refresh)
                .await
            {
                Ok(frame) => json!({ "ok": true, "frame": frame }),
                Err(e) => json!({ "ok": false, "error": e.to_string() }),
            },
            Ok(StdioCommand::SpatialUi {
                observation,
                request,
            }) => match harness
                .execute_spatial_ui_action(&observation, &request)
                .await
            {
                Ok(receipt) => json!({ "ok": true, "receipt": receipt }),
                Err(e) => json!({ "ok": false, "error": e.to_string() }),
            },
            Ok(StdioCommand::Rewind { observation, label }) => {
                let blob = serde_json::to_vec(&observation).unwrap_or_default();
                match harness.save_rewind_checkpoint(&observation, &label, blob) {
                    Ok(snap) => json!({ "ok": true, "checkpoint": snap }),
                    Err(e) => json!({ "ok": false, "error": e.to_string() }),
                }
            }
            Err(e) => json!({ "ok": false, "error": format!("INVALID_JSONL_COMMAND: {e}") }),
        };

        let mut encoded = serde_json::to_string(&resp).unwrap_or_else(|_| "{\"ok\":false}".into());
        encoded.push('\n');
        stdout
            .write_all(encoded.as_bytes())
            .await
            .map_err(|e| PlayerError::StorageIo(format!("stdio write error: {e}")))?;
        stdout
            .flush()
            .await
            .map_err(|e| PlayerError::StorageIo(format!("stdio flush error: {e}")))?;
    }
    Ok(())
}

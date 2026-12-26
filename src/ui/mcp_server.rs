// [LAYER: UI]
//! Native MCP JSON-RPC 2.0 Stdio Server (`heav3ns-player mcp`) exposing 10 Roleplay, Persona &
//! Emergence Observatory tools directly to `HEAV3NS-MICRO` or any MCP host.

use crate::core::harness_orchestrator::PlayerHarness;
use crate::domain::errors::PlayerError;
use crate::domain::harness_types::RoleplayPosture;
use crate::domain::interfaces::ILivingWorldEnv;
use crate::domain::native_types::RoleplayPencilDraft;
use crate::domain::silo_types::PersonaIsolationTier;
use crate::personas::factory::CohortFactory;
use crate::plumbing::roleplay_catalog::{builtin_story_templates, evaluate_story_dice_roll};
use crate::plumbing::world_atlas::plan_world_route;
use crate::{build_living_world, spawn_cohort_preset, spawn_persona_cohort, verify_knc_social_wire};
use serde_json::{json, Value};
use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader};

pub fn mcp_tool_catalog() -> Vec<Value> {
    vec![
        json!({
            "name": "world_status",
            "description": "Inspect active HEAV3NS-PLAYER roleplay posture, Human Override latch, registered personas, Modal HEAV3NS-FLOW gateway status, hysteresis folds, and counters.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "list_personas_and_stories",
            "description": "List all 8 HEAV3NS-CLIENT hero personas (with their assigned LLM models, traits & secret agendas) and all 8 interactive Roleplay Story Templates.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "run_emergent_scene",
            "description": "Inhabit an Elrios town or Story Room with a multi-persona / multi-model cohort (or curated CohortFactory preset such as `model_mirror_experiment`) and observe emergent dialogue, whispers, relationships, and per-model behavioral fingerprints.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "story": { "type": "string", "default": "tpl_courtyard_tea" },
                    "cohort": { "type": "string" },
                    "personas": { "type": "array", "items": { "type": "string" } },
                    "models": { "type": "array", "items": { "type": "string" } },
                    "rounds": { "type": "integer", "default": 6 },
                    "opening_human_chat": { "type": "string" }
                }
            }
        }),
        json!({
            "name": "consult_social_legion",
            "description": "Run the 4-Scout Parallel Social Context Legion (SocialProximity, ConversationTone, NarrativeArc, WorldAtmosphere) for an inhabiting persona.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "hero": { "type": "string", "default": "aisha" },
                    "story": { "type": "string", "default": "tpl_velder_shadows" }
                }
            }
        }),
        json!({
            "name": "preview_roleplay_draft",
            "description": "Pencil-First Roleplay Draft Preview (`SessionVfs` pattern): checks lexical novelty, repetition risk, pose validity, and 2.5D walk end-position before speaking live.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "hero": { "type": "string", "default": "aisha" },
                    "world_key": { "type": "string", "default": "ruben_village" },
                    "say": { "type": "string" },
                    "pose_id": { "type": "string", "default": "stargaze" },
                    "recent_utterances": { "type": "array", "items": { "type": "string" } }
                },
                "required": ["say"]
            }
        }),
        json!({
            "name": "plan_world_route",
            "description": "Compute exact West <-> East Elrios 15-world portal hop route (`ELRIOS_WORLD_CHAIN`, incl. Velder Ship to Hamel).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "from": { "type": "string" },
                    "to": { "type": "string" }
                },
                "required": ["from", "to"]
            }
        }),
        json!({
            "name": "roll_fate_dice",
            "description": "Roll a tabletop d20 fate die matching HEAV3NS-CLIENT's roleplayEngine.ts (`Critical Success`, `Success`, `Complication`, `Dramatic Twist`).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "roller": { "type": "string", "default": "Elesis" },
                    "sides": { "type": "integer", "default": 20 },
                    "seed": { "type": "integer", "default": 42 }
                }
            }
        }),
        json!({
            "name": "verify_knc_social_wire",
            "description": "Verify native elsword-client-core KNC SA handshake, EnterVillage, Public Chat, Whisper Chat, and UDP town pose framing.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "set_roleplay_posture",
            "description": "Switch the 5-stop social autonomy dial (`observe_only`, `whisper_draft`, `emote_and_wander`, `roleplay_active`, `world_autonomous`) or toggle Human Override.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "posture": { "type": "string" },
                    "human_override": { "type": "boolean" }
                }
            }
        }),
        json!({
            "name": "modal_warmup",
            "description": "Wake the Modal RTX PRO 6000 HEAV3NS-FLOW gateway snapshot and inspect models, shards, and Blackwell KV cache status.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "inspect_character_silos",
            "description": "Inspect hermetic per-character cognitive silos (private LUMI-MEMORY/1 records, 4-anchor KV hysteresis stats, secret whispers, inner monologues, and SHA-256 chain lengths).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "persona_id": { "type": "string" }
                }
            }
        }),
        json!({
            "name": "verify_silo_isolation",
            "description": "Run cryptographic SHA-256 stream verification, GLXB v2 shard integrity check, and zero-cross-persona-leakage audit across all active character cognitive silos.",
            "inputSchema": { "type": "object", "properties": {} }
        }),
        json!({
            "name": "query_character_context_pool",
            "description": "Query a character's compressed 8-shard GLXB v2 long-term JSONB archive pool (or trigger a bounded TTL/byte sweep).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "persona_id": { "type": "string" },
                    "query": { "type": "string", "default": "" },
                    "limit": { "type": "integer", "default": 6 },
                    "sweep": { "type": "boolean", "default": false }
                },
                "required": ["persona_id"]
            }
        }),
        json!({
            "name": "govern_silo_containment",
            "description": "Inspect, escalate (Nominal->Monitored->Restricted->Quarantined->Frozen), or operator-release a character's Padded Room containment ladder.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "persona_id": { "type": "string" },
                    "action": { "type": "string", "enum": ["status", "quarantine", "release"], "default": "status" },
                    "tier": { "type": "string", "default": "quarantined" },
                    "reason": { "type": "string" }
                },
                "required": ["persona_id"]
            }
        }),
        json!({
            "name": "auto_roll_narrative_phases",
            "description": "Inspect or advance the active Auto-Rolling Narrative Phases & Milestones plan (pinning LUMI-CONTEXT/1 checkpoints into character GLXB v2 shard pools).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["status", "advance"], "default": "status" },
                    "gate_passed": { "type": "boolean", "default": true },
                    "evidence": { "type": "string", "default": "Verified phase exit gate" },
                    "tick": { "type": "integer", "default": 0 }
                }
            }
        }),
        json!({
            "name": "world_chronicle_blackboard",
            "description": "Read or post strictly-public town lore & milestone announcements on the shared World Chronicle Blackboard (whispers & secrets forbidden).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["list", "post"], "default": "list" },
                    "author_persona_id": { "type": "string", "default": "persona_elsword" },
                    "world_key": { "type": "string", "default": "ruben_village" },
                    "category": { "type": "string", "default": "town_lore" },
                    "title": { "type": "string" },
                    "summary": { "type": "string" }
                }
            }
        }),
        json!({
            "name": "silo_disaster_recovery",
            "description": "Arbiter-grade SHA-256 Disaster Recovery over all character silos (`snapshot`, `scrub`, or `recover` from binary `.jsonb` backups).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["snapshot", "scrub", "recover"], "default": "scrub" },
                    "label": { "type": "string", "default": "mcp_dr_snapshot" }
                }
            }
        }),
        json!({
            "name": "inspect_persona_dossier",
            "description": "Return a character's full Psychological & Behavioral Dossier (PAD affective state, social energy, mood arc, active open threads, Stanford reflections, chemistry seeds, Soul Vault & GLXB v2 shard health).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "persona_id": { "type": "string", "default": "persona_aisha" }
                }
            }
        }),
        json!({
            "name": "set_zone_policy",
            "description": "Inspect or switch the active ZoneContainmentPolicy (`rp_room_slot_only` [default initial test] vs `peaceful_town_observatory`).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "policy": { "type": "string", "enum": ["rp_room_slot_only", "peaceful_town_observatory"] }
                }
            }
        }),
    ]
}

pub async fn handle_mcp_request(harness: &mut PlayerHarness, req: &Value) -> Option<Value> {
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let id = req.get("id").cloned();

    if id.is_none() && method.starts_with("notifications/") {
        return None;
    }
    let reply_id = id.unwrap_or(Value::Null);

    match method {
        "initialize" => Some(json!({
            "jsonrpc": "2.0",
            "id": reply_id,
            "result": {
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": {
                    "name": "heav3ns-player",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        })),
        "ping" => Some(json!({ "jsonrpc": "2.0", "id": reply_id, "result": {} })),
        "tools/list" => Some(json!({
            "jsonrpc": "2.0",
            "id": reply_id,
            "result": { "tools": mcp_tool_catalog() }
        })),
        "tools/call" => {
            let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
            let tool_name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));

            match dispatch_mcp_tool(harness, tool_name, &args).await {
                Ok(payload) => Some(json!({
                    "jsonrpc": "2.0",
                    "id": reply_id,
                    "result": {
                        "content": [{
                            "type": "text",
                            "text": serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".into())
                        }],
                        "structuredContent": payload,
                        "isError": false
                    }
                })),
                Err(err) => Some(json!({
                    "jsonrpc": "2.0",
                    "id": reply_id,
                    "result": {
                        "content": [{ "type": "text", "text": err.to_string() }],
                        "isError": true
                    }
                })),
            }
        }
        other => Some(json!({
            "jsonrpc": "2.0",
            "id": reply_id,
            "error": {
                "code": -32601,
                "message": format!("Method not found: {other}")
            }
        })),
    }
}

async fn dispatch_mcp_tool(
    harness: &mut PlayerHarness,
    name: &str,
    args: &Value,
) -> Result<Value, PlayerError> {
    match name {
        "world_status" => {
            let flow_status = harness.flow_gateway_status().await;
            let c = harness.counters();
            Ok(json!({
                "posture": harness.posture(),
                "human_override_latched": harness.is_human_override_latched(),
                "registered_personas": harness.list_personas().len(),
                "hysteresis_folds": harness.hysteresis_fold_count(),
                "flow_gateway": flow_status,
                "counters": {
                    "ticks_processed": c.ticks_processed,
                    "public_messages_emitted": c.public_messages_emitted,
                    "whispers_emitted": c.whispers_emitted,
                    "emotes_emitted": c.emotes_emitted,
                    "dice_rolls_emitted": c.dice_rolls_emitted,
                    "pencil_previews": c.pencil_previews,
                    "legion_consults": c.legion_consults,
                }
            }))
        }
        "list_personas_and_stories" => Ok(json!({
            "factories": harness.list_persona_factories(),
            "cohort_presets": CohortFactory::list_presets(),
            "personas": harness.list_personas(),
            "stories": builtin_story_templates(),
        })),
        "run_emergent_scene" => {
            let story = args
                .get("story")
                .and_then(Value::as_str)
                .unwrap_or("tpl_courtyard_tea");
            let rounds = args
                .get("rounds")
                .and_then(Value::as_u64)
                .unwrap_or(6)
                .clamp(1, 30) as u32;
            let hero_list: Vec<String> = args
                .get("personas")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(ToString::to_string)
                        .collect()
                })
                .filter(|v: &Vec<String>| !v.is_empty())
                .unwrap_or_else(|| vec!["aisha".into(), "raven".into(), "eve".into()]);
            let model_list: Vec<String> = args
                .get("models")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter_map(Value::as_str)
                        .map(ToString::to_string)
                        .collect()
                })
                .unwrap_or_default();
            let flow_status = harness.flow_gateway_status().await;
            let mut world = build_living_world("mcp-scene", story)?;
            if let Some(preset) = args.get("cohort").and_then(Value::as_str) {
                let _ = spawn_cohort_preset(&mut world, preset, &flow_status.model, &model_list)?;
            } else {
                let specs: Vec<(String, Option<String>)> = hero_list
                    .into_iter()
                    .enumerate()
                    .map(|(i, h)| (h, model_list.get(i).cloned()))
                    .collect();
                let _ = spawn_persona_cohort(&mut world, &specs, &flow_status.model)?;
            }
            if let Some(opening) = args.get("opening_human_chat").and_then(Value::as_str) {
                world.inject_human_chat("Traveler", opening);
            }
            let summary = harness
                .run_social_scene(&mut world, rounds, 6, 1.0 / 60.0)
                .await?;
            Ok(serde_json::to_value(summary).unwrap_or_else(|_| json!({})))
        }
        "consult_social_legion" => {
            let hero = args.get("hero").and_then(Value::as_str).unwrap_or("aisha");
            let story = args
                .get("story")
                .and_then(Value::as_str)
                .unwrap_or("tpl_velder_shadows");
            let flow_status = harness.flow_gateway_status().await;
            let mut world = build_living_world("mcp-legion", story)?;
            let spawned = spawn_persona_cohort(
                &mut world,
                &[(hero.to_string(), None), ("raven".to_string(), None)],
                &flow_status.model,
            )?;
            let obs = world.observe_as(&spawned[0].persona_id)?;
            let brief = harness.consult_social_legion(&obs)?;
            Ok(serde_json::to_value(brief).unwrap_or_else(|_| json!({})))
        }
        "preview_roleplay_draft" => {
            let hero = args.get("hero").and_then(Value::as_str).unwrap_or("aisha");
            let world_key = args
                .get("world_key")
                .and_then(Value::as_str)
                .unwrap_or("ruben_village");
            let say = args
                .get("say")
                .and_then(Value::as_str)
                .unwrap_or("Evening under the lanterns!")
                .to_string();
            let pose = args
                .get("pose_id")
                .and_then(Value::as_str)
                .map(ToString::to_string);
            let recent: Vec<String> = args
                .get("recent_utterances")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(ToString::to_string)
                        .collect()
                })
                .unwrap_or_default();
            let persona = harness.resolve_persona(&format!("persona_{hero}"), hero);
            let rep = harness.preview_roleplay_draft(
                &persona,
                world_key,
                &RoleplayPencilDraft {
                    persona_id: persona.persona_id.clone(),
                    say: Some(say),
                    emote_action: None,
                    whisper_to: None,
                    whisper_text: None,
                    pose_id: pose,
                    move_x: 1,
                    walk_ticks: 10,
                },
                &recent,
                1.0 / 60.0,
            )?;
            Ok(serde_json::to_value(rep).unwrap_or_else(|_| json!({})))
        }
        "plan_world_route" => {
            let from = args
                .get("from")
                .and_then(Value::as_str)
                .unwrap_or("ruben_village");
            let to = args
                .get("to")
                .and_then(Value::as_str)
                .unwrap_or("hamel_village");
            Ok(serde_json::to_value(plan_world_route(from, to)).unwrap_or_else(|_| json!({})))
        }
        "roll_fate_dice" => {
            let roller = args.get("roller").and_then(Value::as_str).unwrap_or("Elesis");
            let sides = args.get("sides").and_then(Value::as_u64).unwrap_or(20) as u32;
            let seed = args.get("seed").and_then(Value::as_u64).unwrap_or(42);
            Ok(serde_json::to_value(evaluate_story_dice_roll(roller, sides, seed))
                .unwrap_or_else(|_| json!({})))
        }
        "verify_knc_social_wire" => {
            let rep = verify_knc_social_wire()?;
            Ok(serde_json::to_value(rep).unwrap_or_else(|_| json!({})))
        }
        "set_roleplay_posture" => {
            if let Some(raw) = args.get("posture").and_then(Value::as_str) {
                let posture = match raw.trim().to_ascii_lowercase().as_str() {
                    "observe" | "observe_only" => RoleplayPosture::ObserveOnly,
                    "draft" | "whisper_draft" => RoleplayPosture::WhisperDraft,
                    "wander" | "emote_and_wander" => RoleplayPosture::EmoteAndWander,
                    "autonomous" | "world_autonomous" => RoleplayPosture::WorldAutonomous,
                    _ => RoleplayPosture::RoleplayActive,
                };
                harness.set_posture(posture);
            }
            if let Some(ov) = args.get("human_override").and_then(Value::as_bool) {
                harness.set_human_override(ov);
            }
            Ok(json!({
                "ok": true,
                "posture": harness.posture(),
                "human_override_latched": harness.is_human_override_latched()
            }))
        }
        "modal_warmup" => {
            let status = harness.warmup_flow_gateway().await?;
            Ok(serde_json::to_value(status).unwrap_or_else(|_| json!({})))
        }
        "inspect_character_silos" => {
            if let Some(pid) = args.get("persona_id").and_then(Value::as_str) {
                let (summary, memories) = harness.inspect_character_silo(pid)?;
                Ok(json!({ "summary": summary, "memories": memories }))
            } else {
                Ok(json!({ "silos": harness.list_character_silos() }))
            }
        }
        "verify_silo_isolation" => {
            let audit = harness.verify_silo_isolation();
            Ok(serde_json::to_value(audit).unwrap_or_else(|_| json!({})))
        }
        "query_character_context_pool" => {
            let pid = args
                .get("persona_id")
                .and_then(Value::as_str)
                .ok_or_else(|| PlayerError::Validation("persona_id is required".into()))?;
            let do_sweep = args.get("sweep").and_then(Value::as_bool).unwrap_or(false);
            let sweep_rep = if do_sweep {
                Some(harness.sweep_character_context_pool(
                    pid,
                    24 * 3_600 * 1_000,
                    128,
                    4 * 1024 * 1024,
                )?)
            } else {
                None
            };
            let query = args.get("query").and_then(Value::as_str).unwrap_or("");
            let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(6) as usize;
            let summary = harness.character_context_pool_summary(pid)?;
            let hits = harness.query_character_context_pool(pid, query, limit)?;
            Ok(json!({
                "summary": summary,
                "hits": hits,
                "sweep": sweep_rep,
            }))
        }
        "govern_silo_containment" => {
            let pid = args
                .get("persona_id")
                .and_then(Value::as_str)
                .ok_or_else(|| PlayerError::Validation("persona_id is required".into()))?;
            let action = args
                .get("action")
                .and_then(Value::as_str)
                .unwrap_or("status");
            let reason = args
                .get("reason")
                .and_then(Value::as_str)
                .unwrap_or("Operator review");
            let status = match action {
                "quarantine" => {
                    let tier = match args
                        .get("tier")
                        .and_then(Value::as_str)
                        .unwrap_or("quarantined")
                        .to_ascii_lowercase()
                        .as_str()
                    {
                        "monitored" => PersonaIsolationTier::Monitored,
                        "restricted" => PersonaIsolationTier::Restricted,
                        "frozen" => PersonaIsolationTier::Frozen,
                        _ => PersonaIsolationTier::Quarantined,
                    };
                    harness.quarantine_character_silo(pid, tier, reason)?
                }
                "release" => harness.release_character_silo_quarantine(pid, reason)?,
                _ => harness.character_containment_status(pid)?,
            };
            Ok(serde_json::to_value(status).unwrap_or_else(|_| json!({})))
        }
        "auto_roll_narrative_phases" => {
            let action = args
                .get("action")
                .and_then(Value::as_str)
                .unwrap_or("status");
            if action == "advance" {
                let passed = args
                    .get("gate_passed")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                let evidence = args
                    .get("evidence")
                    .and_then(Value::as_str)
                    .unwrap_or("Verified phase exit gate");
                let tick = args.get("tick").and_then(Value::as_u64).unwrap_or(0);
                let outcome = harness.verify_and_roll_narrative_phase(passed, evidence, tick);
                Ok(json!({
                    "outcome": outcome,
                    "plan": harness.narrative_phase_plan(),
                }))
            } else {
                Ok(serde_json::to_value(harness.narrative_phase_plan())
                    .unwrap_or_else(|_| json!({})))
            }
        }
        "world_chronicle_blackboard" => {
            let action = args
                .get("action")
                .and_then(Value::as_str)
                .unwrap_or("list");
            if action == "post" {
                let author = args
                    .get("author_persona_id")
                    .and_then(Value::as_str)
                    .unwrap_or("persona_elsword");
                let world_key = args
                    .get("world_key")
                    .and_then(Value::as_str)
                    .unwrap_or("ruben_village");
                let category = args
                    .get("category")
                    .and_then(Value::as_str)
                    .unwrap_or("town_lore");
                let title = args
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or("Town Bulletin");
                let summary = args
                    .get("summary")
                    .and_then(Value::as_str)
                    .unwrap_or("Lanterns lit across the square.");
                let entry =
                    harness.post_chronicle_event(author, world_key, category, title, summary)?;
                Ok(json!({ "posted": true, "entry": entry }))
            } else {
                Ok(json!({
                    "epoch": harness.chronicle_epoch(),
                    "entries": harness.list_chronicle_entries(),
                }))
            }
        }
        "silo_disaster_recovery" => {
            let action = args
                .get("action")
                .and_then(Value::as_str)
                .unwrap_or("scrub");
            match action {
                "snapshot" => {
                    let label = args
                        .get("label")
                        .and_then(Value::as_str)
                        .unwrap_or("mcp_dr_snapshot");
                    let rec = harness.create_silo_dr_backup(label)?;
                    Ok(serde_json::to_value(rec).unwrap_or_else(|_| json!({})))
                }
                "recover" => {
                    let (rec, count) = harness.recover_silo_dr_backup()?;
                    Ok(json!({ "recovered": true, "backup": rec, "restored_silos": count }))
                }
                _ => {
                    let rep = harness.scrub_silo_dr_backups()?;
                    Ok(serde_json::to_value(rep).unwrap_or_else(|_| json!({})))
                }
            }
        }
        "inspect_persona_dossier" => {
            let pid = args
                .get("persona_id")
                .and_then(Value::as_str)
                .unwrap_or("persona_aisha");
            let (summary, memories) = harness.inspect_character_silo(pid)?;
            let persona = harness.resolve_persona(pid, &summary.display_name);
            let reflections: Vec<String> = memories
                .iter()
                .filter(|m| m.tier == crate::domain::silo_types::CharacterMemoryTier::SemanticSummary)
                .map(|m| m.content.clone())
                .collect();
            Ok(json!({
                "persona_id": pid,
                "display_name": summary.display_name,
                "hero_id": persona.hero_id,
                "archetype": persona.archetype,
                "model_id": summary.model_id,
                "affective_state": summary.affective_state,
                "open_threads": summary.open_threads,
                "reflections": reflections,
                "bond_seeds": persona.bond_seeds,
                "isolation_tier": summary.isolation_tier,
                "soul_integrity_verified": summary.soul_integrity_verified,
                "chain_verified": summary.chain_verified,
                "context_pool": summary.context_pool,
            }))
        }
        "set_zone_policy" => {
            if let Some(raw) = args.get("policy").and_then(Value::as_str) {
                let policy = match raw.trim().to_ascii_lowercase().as_str() {
                    "peaceful_town_observatory" | "town" => {
                        crate::plumbing::rp_room_policy::ZoneContainmentPolicy::PeacefulTownObservatory
                    }
                    _ => crate::plumbing::rp_room_policy::ZoneContainmentPolicy::RpRoomSlotOnly,
                };
                harness.set_zone_policy(policy);
            }
            Ok(json!({
                "zone_policy": harness.zone_policy(),
                "is_rp_room_only": harness.zone_policy().is_rp_room_only(),
            }))
        }
        other => Err(PlayerError::Validation(format!(
            "Unknown MCP tool '{other}'"
        ))),
    }
}

pub async fn run_mcp_stdio_server(harness: &mut PlayerHarness) -> Result<(), PlayerError> {
    let stdin = BufReader::new(io::stdin());
    let mut lines = stdin.lines();
    let mut stdout = io::stdout();

    while let Some(line) = lines
        .next_line()
        .await
        .map_err(|e| PlayerError::StorageIo(format!("mcp stdin error: {e}")))?
    {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(trimmed) {
            Ok(req) => handle_mcp_request(harness, &req).await,
            Err(e) => Some(json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": format!("Parse error: {e}") }
            })),
        };
        if let Some(resp) = reply {
            let mut out = serde_json::to_string(&resp).unwrap_or_else(|_| "{}".into());
            out.push('\n');
            stdout
                .write_all(out.as_bytes())
                .await
                .map_err(|e| PlayerError::StorageIo(format!("mcp stdout error: {e}")))?;
            stdout
                .flush()
                .await
                .map_err(|e| PlayerError::StorageIo(format!("mcp flush error: {e}")))?;
        }
    }
    Ok(())
}

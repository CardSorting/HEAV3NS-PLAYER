<!-- [LAYER: UI] -->
# KB-07: HTTP, CLI, MCP & Stdio API Reference

Complete operational surface for **HEAV3NS-PLAYER** across its CLI binary, 34-route Axum HTTP control plane, Prometheus `/metrics`, 17 Native MCP JSON-RPC 2.0 tools, Stdio JSONL worker, and Node CDP browser bridge.

---

## 1. CLI Subcommands (`src/ui/cli.rs`)

| Command | Purpose & Key Flags |
| :--- | :--- |
| `heav3ns-player status` | Unified observatory dashboard (AI gateway reachability, cast/cohorts, binary WAL audit & quickstart) |
| `heav3ns-player doctor` | Runs `PD-01..PD-06` preflight checks (`--data-dir`, `--modal-url`) |
| `heav3ns-player flight` | Runs `RP-01..RP-10` deterministic offline flight suite (`--data-dir`, `--modal-url`) |
| `heav3ns-player scene` (alias `demo`) | Runs multi-persona emergent scene (`--story`, `--cohort`, `--personas`, `--models`, `--rounds`, `--posture`, `--say`, `--transcript`) |
| `heav3ns-player populate-room` | Populates up to 4 live RP Room cast slots (`0..=3`, `RpRoomSlotOnly`) on `HEAV3NS-SERVER` (`--server-url`, `--room-id`, `--story`, `--cohort`, `--models`, `--rounds`, `--leave-on-exit`, `--transcript`) |
| `heav3ns-player dossier` | Prints a human-readable Character Psychological & Behavioral Dossier (`--persona`, `--cohort` auto-routed for all 8 heroes, `--story`, `--rounds`) |
| `heav3ns-player compare` | Runs a `model_mirror_experiment` and prints a side-by-side Cross-Model Behavioral Scorecard (`--models`, `--story`, `--rounds`) |
| `heav3ns-player routes` | Prints the complete self-documenting HTTP Control Plane route table |
| `heav3ns-player personas` | Prints JSON descriptors of all 8 hero factories, 4 cohort presets & blueprints |
| `heav3ns-player stories` | Prints all 8 interactive `HEAV3NS-CLIENT` Story Templates |
| `heav3ns-player silos` | Runs a multi-persona Velder scene and prints full cryptographic `SiloIsolationAuditReport` |
| `heav3ns-player phases` | Auto-rolls all 4 narrative phases (`--story`, `--rounds`) and prints `phase_plan` + `silo_audit` |
| `heav3ns-player preview` | Pencil-first dry-run check (`--hero`, `--world`, `--say`, `--pose`) |
| `heav3ns-player legion` | Runs 4-Scout Parallel Social Context Legion (`--hero`, `--story`) |
| `heav3ns-player route` | Computes 15-world Elrios route (`--from`, `--to`) |
| `heav3ns-player knc-check` | Verifies native `elsword-client-core` KNC SA + Chat + Whisper + UDP wire |
| `heav3ns-player modal-status` / `modal-warmup` | Inspects or wakes Modal RTX PRO 6000 `HEAV3NS-FLOW` gateway (`--modal-url`, `--model`, `--api-key`, `--modal-key`, `--modal-secret`, `--strict-flow`) |
| `heav3ns-player bench` | Multi-scene latency & emergence benchmark (`--scenes`, `--rounds`) |
| `heav3ns-player serve` | Starts Axum HTTP control plane (`--addr`, `--posture`, `--data-dir`, `--warmup-modal`, `--spawn-flow`) |
| `heav3ns-player mcp` | Starts Native MCP JSON-RPC 2.0 stdio server (17 tools) |
| `heav3ns-player stdio` | Starts multiplexed JSONL stdio worker |
| `heav3ns-player audit` | Audits `HPLR\x01` WAL integrity and verifies `plain_json_files=0` (`--data-dir`) |
| `heav3ns-player bridge-info` | Prints end-to-end live Modal + `HEAV3NS-CLIENT` CDP bridge quickstart |

---

## 2. Axum HTTP Control Plane (`34` Routes · `src/ui/http_api.rs` & `http_silo_routes.rs`)

| Method & Path | Description |
| :--- | :--- |
| `GET /` | Zero-dependency live interactive Roleplay & Emergence Observatory Cockpit UI (`src/ui/http_cockpit.rs`) |
| `GET /healthz` | Liveness probe (`status: "ok"`, `mode: "roleplay_emergence_observatory"`) |
| `GET /metrics` | Prometheus `0.0.4` counters & gauges (`ticks`, `public_messages`, `whispers`, `emotes`, `human_yields`, `reflex_avg_us`, `flow_live_calls`, `flow_cached_tokens`) |
| `GET /v1/player/state` | Active posture, override latch, directive, registered personas & counters |
| `GET /v1/player/personas` · `POST /v1/player/personas` | List active personas or register a custom `AgentPersona` |
| `GET /v1/player/personas/factories` | List registered persona factory descriptors & cohort presets |
| `POST /v1/player/personas/spawn` | Spawn a persona from a factory with `PersonaSpawnOptions` overrides |
| `GET /v1/player/silos` | List all active character cognitive silo summaries |
| `POST /v1/player/silos/verify` | Verify SHA-256 chains, `GLXB` v2 pools, Soul Vaults & zero cross-persona leakage |
| `POST /v1/player/silos/dr/snapshot` · `scrub` · `recover` | Arbiter SHA-256 Disaster Recovery snapshot, scrub, and restore |
| `GET /v1/player/silos/:persona_id` | Inspect a character's silo summary & private `LUMI-MEMORY/1` records |
| `GET /v1/player/silos/:persona_id/dossier` | Structured Character Psychological & Behavioral Dossier (PAD affect, open threads, reflections, bonds, safety) |
| `POST /v1/player/silos/:persona_id/memory` | Write a memory record (screened by `TITAN-FIREWALL` & secret redactor) |
| `POST /v1/player/silos/:persona_id/consolidate` | Consolidate episodic memory & spill archive batch into `GLXB` v2 shard pool |
| `GET /v1/player/silos/:persona_id/pool` | Inspect 8-shard `GLXB` v2 compressed context pool summary |
| `POST /v1/player/silos/:persona_id/pool/query` · `sweep` | Anchor-aware archive recall query or bounded TTL/byte pool sweep |
| `POST /v1/player/silos/:persona_id/quarantine` · `release` | Escalate or operator-release a character's Padded Room containment tier |
| `GET /v1/player/chronicle` · `POST /v1/player/chronicle` | List or publish strictly-public `WorldChronicleBlackboard` events |
| `GET /v1/player/phases` · `POST /v1/player/phases/advance` | Inspect or verify-and-roll active Auto-Rolling Narrative Phases |
| `GET /v1/player/flow-status` · `POST /v1/player/modal-warmup` | Inspect or wake Modal `HEAV3NS-FLOW` gateway |
| `GET /v1/player/world-route?from=...&to=...` | Plan West ↔ East 15-world Elrios portal hops |
| `POST /v1/player/tick` | Execute `60 Hz` peaceful reflex tick (with optional `async_strategy: true`) |
| `POST /v1/player/roleplay/turn` | Trigger a single persona roleplay turn |
| `POST /v1/player/scene` | Run a full multi-persona, multi-model emergent scene |
| `POST /v1/player/legion` · `POST /v1/player/preview-draft` | Consult 4-Scout Social Legion or Pencil-First Draft Preview |
| `POST /v1/player/posture` · `POST /v1/player/override` | Switch 5-stop `RoleplayPosture` or toggle `0 ms` Human Override |
| `POST /v1/player/spatial-ui` · `POST /v1/player/spatial-ui/batch` | Execute single or outcome-verified batch spatial UI actions |
| `POST /v1/player/rewind` · `POST /v1/player/rewind/restore` | Save or restore atomic `RWND` world+silo SHA-256 rewind checkpoints |
| `POST /v1/player/knc/verify` | Run live native KNC social wire verification |

---

## 3. Native MCP JSON-RPC 2.0 Tools (`19` Tools · `src/ui/mcp_server.rs`)

Protocol: `2024-11-05` (`initialize`, `ping`, `tools/list`, `tools/call`):
1. `world_status` · 2. `list_personas_and_stories` · 3. `run_emergent_scene` · 4. `consult_social_legion` · 5. `preview_roleplay_draft` · 6. `plan_world_route` · 7. `roll_fate_dice` · 8. `verify_knc_social_wire` · 9. `set_roleplay_posture` · 10. `modal_warmup` · 11. `inspect_character_silos` · 12. `verify_silo_isolation` · 13. `query_character_context_pool` · 14. `govern_silo_containment` · 15. `auto_roll_narrative_phases` · 16. `world_chronicle_blackboard` · 17. `silo_disaster_recovery` · 18. `inspect_persona_dossier` · 19. `set_zone_policy`.

---

## 4. Stdio JSONL RPC (`src/ui/stdio_worker.rs`) & Node CDP Bridge (`bridge/`)

- **Stdio JSONL Ops (`{"op": "..."}`):** `ping`, `state`, `set_posture`, `set_override`, `tick`, `spatial_ui`, `rewind`.
- **Node CDP Bridge Flags (`bridge/heav3ns-player-bridge.mjs`):** `--cdp-port` (`9222`), `--player-url` (`http://127.0.0.1:8095`), `--persona` (`aisha`), `--model` (`meta-models/Muse-Glimmer-1.5-30B-NVFP4`), `--target-match` (`5178`), `--hz` (`20`), `--vision-hz` (`0.5`), `--vision-width` (`512`), `--hud`, `--dry-run`, `--allow-town-walk` *(omitting `--allow-town-walk` keeps `rpRoomOnly = true` locked by default)*.

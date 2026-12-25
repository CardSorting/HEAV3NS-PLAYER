<!-- [LAYER: UI] -->
# HEAV3NS-PLAYER Operations Guide

Authoritative operator reference for running, monitoring, governing, auditing, and recovering **HEAV3NS-PLAYER** in headless observatory mode, Axum HTTP control-plane mode, Native MCP mode, and live `HEAV3NS-CLIENT` CDP bridge deployments.

---

## 1. Health, Telemetry & Governance Probes

| Endpoint | Purpose | Expected Behavior |
| :--- | :--- | :--- |
| `GET /healthz` | Control-plane liveness | Always HTTP `200` (`status: "ok"`, `mode: "roleplay_emergence_observatory"`) |
| `GET /metrics` | Prometheus `0.0.4` text exposition | Exposes `heav3ns_player_ticks_total`, `public_messages_total`, `whispers_total`, `emotes_total`, `human_yields_total`, `reflex_avg_us`, `flow_live_calls_total`, `flow_cached_tokens_total` |
| `GET /v1/player/state` | Live harness posture, override latch, active directive & counters | HTTP `200` JSON snapshot |
| `GET /v1/player/flow-status` | Live Modal/local `HEAV3NS-FLOW` gateway reachability & KV cache stats | HTTP `200` `FlowGatewayStatus` (`healthy`, `ready`, `models_count`, `shards_count`, `kv_cache_available`, `last_ttft_ms`, `last_output_tps`) |
| `POST /v1/player/silos/verify` | Cryptographic SHA-256 chain, `GLXB` v2 shard, Soul Vault & zero-leak audit | HTTP `200` `SiloIsolationAuditReport` (`all_chains_verified=true`, `all_shard_pools_verified=true`, `all_souls_verified=true`, `zero_cross_persona_leakage=true`) |
| `POST /v1/player/silos/dr/scrub` | Arbiter SHA-256 DR verification over `.jsonb` silo backups | HTTP `200` `SiloDrScrubReport` (`corrupted_backups=0`) |
| `GET /v1/player/phases` | Active Auto-Rolling Narrative Phase & Milestone ledger | HTTP `200` `NarrativePhasePlan` |

---

## 2. Pre-Deployment & Post-Incident Checklist

Run these commands before promoting any build or after any crash, Modal failover, or silo containment incident:

```bash
# 1. Automated 6-check Preflight Doctor & 10-scenario Flight Suite
cargo run --quiet -- doctor
cargo run --quiet -- flight

# 2. Verify zero plain .json files and clean CRC32 HPLR v1 WAL integrity
cargo run --quiet -- audit --data-dir .heav3ns-player-data

# 3. Verify native KNC social wire framing
cargo run --quiet -- knc-check

# 4. Run MEOW-JOY architectural, rot, and documentation sovereignty gates
"/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow" joy check . --rot --theme zenith
"/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow" joy docs-check .
```

---

## 3. Social Autonomy Dial (`RoleplayPosture`) & Emergency Override

Operators can throttle or pause live inhabitation at any time without restarting the process:

| Posture | Movement | Emotes/Poses | Public Chat/Whispers/Dice | Spatial UI | World Portal Travel |
| :--- | :---: | :---: | :---: | :---: | :---: |
| `observe_only` | No | No | No | No | No |
| `whisper_draft` | No | No | Draft only | No | No |
| `emote_and_wander` | Yes | Yes | No | No | No |
| `roleplay_active` | Yes | Yes | Yes | Yes | No |
| `world_autonomous` | Yes | Yes | Yes | Yes | Yes |

- **Immediate 0ms Override:** `curl -X POST http://127.0.0.1:8095/v1/player/override -H 'Content-Type: application/json' -d '{"active":true}'` (or press any key in `HEAV3NS-CLIENT`).
- **Downgrade Posture:** `curl -X POST http://127.0.0.1:8095/v1/player/posture -H 'Content-Type: application/json' -d '{"posture":"observe_only"}'`.

---

## 4. Environment Configuration Reference

| Variable | Default | Scope / Behavior |
| :--- | :--- | :--- |
| `HEAV3NS_FLOW_MODAL_URL` (aliases: `MODAL_FLOW_URL`, `HEAV3NS_FLOW_URL`) | `http://127.0.0.1:8090` | Primary Modal or local `HEAV3NS-FLOW` gateway base URL; `.modal.run` / `modal.host` raises per-turn timeout to `4500 ms` |
| `MUSE_GLIMMER_MODEL` (alias: `HEAV3NS_FLOW_MODEL`) | `meta-models/Muse-Glimmer-1.5-30B-NVFP4` | Default LLM model assigned to personas without an explicit override |
| `HEAV3NS_FLOW_REASONING_EFFORT` | `low` | Reasoning effort forwarded to `/v1/chat/completions` |
| `HEAV3NS_FLOW_API_KEY` (alias: `MODAL_FLOW_API_KEY`) | Unset | Optional `Authorization: Bearer <key>` header |
| `MODAL_PROXY_KEY` / `MODAL_PROXY_SECRET` | Unset | Optional `Modal-Key` & `Modal-Secret` proxy auth headers |
| `HEAV3NS_FLOW_BIN` | `/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow` | Local binary path used when launching `serve --spawn-flow` |
| `HEAV3NS_SERVER_URL` | `http://127.0.0.1:8080` | Target `HEAV3NS-SERVER` base URL for `populate-room` (`HeavensServerRpRoomClient`, strictly restricted to RP room endpoints) |

---

## 5. Binary-Only On-Disk Layout (`0` Plain `.json` Files)

```text
<data-dir>/
├── replay.hplr                       # CRC32-authenticated HPLR\x01 binary WAL (ticks, RP turns, legion, pencil, CUA, rewind)
├── narrative_phases.jsonb            # Crash-persistent FileNarrativePhaseStore active 4-phase story ledger
├── world_chronicle.jsonb             # Strictly-public WorldChronicleBlackboard binary archive
├── silos/                            # Hermetic per-character cognitive silo root
│   ├── <persona_id>.jsonb            # Persisted LUMI-MEMORY/1 records, SoulVault FNV-1a seal, PaddedRoom state, stream heads
│   └── pools/
│       └── <persona_id>/             # Per-character 8-shard GLXB v2 compressed archive pool
│           ├── manifest.jsonb        # Shard catalog, batch counts, and SHA-256 digests
│           └── shard_0000..0007.jsonb # Zlib-compressed FNV-1a bucketed episodic & LUMI-CONTEXT/1 batches
└── dr_vault/                         # Arbiter SiloDrVault backups (ADR-0022)
    └── dr_<timestamp>_<label>.jsonb  # SHA-256 verified full-silo point-in-time backup
```

---

## 6. Incident Recovery Playbooks

For deterministic triage, quarantine release, DR restoration, live RP room population, and experiment recipes (`PB-001`–`PB-008`), see the [Playbooks Index](playbooks/README.md).

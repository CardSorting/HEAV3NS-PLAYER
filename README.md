# HEAV3NS-PLAYER — Roleplay, Persona & Emergent Behavior Observatory for HEAV3NS-CLIENT

`HEAV3NS-PLAYER` is a native Rust + Node.js **living-world roleplay inhabitation and emergent behavior observatory** for [`HEAV3NS-CLIENT`](file:///Users/bozoegg/Downloads/HEAV3NS-GAME/HEAV3NS-CLIENT-main). It strips away all PvP and dungeon combat so AI personas powered by **heterogeneous LLM models** can peacefully inhabit Elrios towns and interactive Story Rooms, engage in unique public chat, private whispers, expressive `/me` emotes, tabletop d20 fate rolls, poses, and cross-world travel—while capturing rich **per-model emergence telemetry** and branchable SHA-256 rewind timelines.

It directly unifies three sibling HEAV3NS projects:

| Sibling Repository | Native Role in `HEAV3NS-PLAYER` |
|---|---|
| **[`HEAV3NS-CLIENT`](file:///Users/bozoegg/Downloads/HEAV3NS-GAME/HEAV3NS-CLIENT-main)** | Directly links `elsword-client-core` for 2.5D LineMap town physics & authentic KNC social wire (`EVENT_ACCEPT_CONNECTION_NOT` SA handshake, `EnterVillage`, Public Chat, Whisper Chat, UDP town pose sync); mirrors all 8 heroes, 8 `roleplayEngine.ts` Story Templates, 5 Room Moods, tabletop d20 Fate Dice, social poses, and the 15-world `ELRIOS_WORLD_CHAIN`; live WebGL2/DOM bridge in `bridge/`. |
| **[`HEAV3NS-FLOW`](file:///Users/bozoegg/Desktop/HEAV3NS-FLOW)** | Primary AI Gateway & multi-model inference provider deployed on **Modal** (RTX PRO 6000 Blackwell serving `meta-models/Muse-Glimmer-1.5-30B-NVFP4`) or local `heav3ns-flow serve --silo llm`. Routes per-persona `model_id` and `temperature`, multimodal `image_url` viewport vision, structured `perform_roleplay_turn` tool calling, per-persona `continuation_id`/`parent_continuation_id` KV prefix chaining (`kv_write_policy: "default"`), `/v1/computer-use/step`, and `/v1/knowledge-bridge/*`. |
| **[`HEAV3NS-MICRO`](file:///Users/bozoegg/Desktop/HEAV3NS-MICRO%20copy)** | Directly links `heav3ns-micro`, `heav3ns-telemetry`, and `meow-joy`: 5-Zone Joyzoning, 4-Scout Parallel Social Context Legion, Pencil-First Draft Preview (`SessionVfs` novelty & repetition guard), Outcome-Verified Social CUA Batch Settlement, SHA-256 Branchable Rewind CAS, 4-Breakpoint Hysteresis KV Folding, Binary-Only CRC32 WAL (`HPLR\x01`, `0` plain `.json`), RLVR Emergence Telemetry, and Native MCP JSON-RPC 2.0 server. |

---

## Core Mission: Observing Unique & Emergent Multi-Model Societies

- **All 8 `HEAV3NS-CLIENT` Heroes as Full World Inhabitants:** Elsword, Aisha, Rena, Raven, Eve, Chung, Ara, and Elesis—each with an archetype, voice style, personality traits, secret agenda, favorite Elrios town, preferred poses, customizable sampling temperature, **Pairwise Chemistry Bonds (`PairwiseBondSeed`)** that seed authentic lore relationships on spawn, and **personalized 2.5D body language** (`personal_space_cm` comfort radius and `wanderlust` strolling cadence).
- **Conversational Gravity & Emergent Turn Initiative:** Instead of rigid mechanical round-robin speaking order, `select_next_emergent_speaker` dynamically weights who responds next using direct mentions, whisper pulls, `social_triggers` resonance, pairwise chemistry bonds, `talkativeness`, and anti-monopolization fairness—while injecting live in-room chemistry hooks and topic callbacks into every turn.
- **Heterogeneous Multi-Model Cohorts & Divergence Observatory:** Assign different LLM models to different personas in the exact same town or Story Room (e.g., `Aisha` on Modal `meta-models/Muse-Glimmer-1.5-30B-NVFP4`, `Raven` on `claude-sonnet-4`, `Eve` on `gpt-4o`) and observe how distinct models diverge in novelty, **vocabulary richness**, **social reciprocity**, **whisper-to-public ratio**, emote expressiveness, emotional range, pose repertoire, pairwise relationship affinity/trust graphs, and human-readable **`model_divergence_notes` + `--transcript`** theater logs.
- **Strictly Peaceful World Inhabitation:** Zero PvP, zero dungeons, zero combat keys (`attack_z=false`, `attack_x=false`, `skill_slot=0`, `awake=false` enforced at both the reflex controller and physics boundary).
- **5-Stop Social Autonomy Dial (`RoleplayPosture`):** `observe_only` → `whisper_draft` → `emote_and_wander` → `roleplay_active` → `world_autonomous` — with **0ms Human Override** the instant you press a key or type in `#inp-chat`.
- **Branchable "What-If" Time-Machine Rewind:** Snapshot the entire multi-persona world AND every character's cognitive silo (positions, chat chronicle, relationship graph, mood, chapter, and private character memories) into SHA-256 verified CAS checkpoints, let a scene diverge, and rewind cleanly with zero "future memory bleed" across alternate emergent branches.
- **Hermetic Per-Character Cognitive Silos (`HEAV3NS-MICRO` Methodologies):** Every inhabiting persona owns an isolated `PersonaCognitiveSilo` inside a bounded LRU `PersonaSiloPool` (`BotRuntimePool` `G1`/`G175`):
  - **Private `LUMI-MEMORY/1` + 4-Breakpoint KV Hysteresis:** Each character retains its own pinned `CoreIdentity` & `secret_agenda` anchors, subjective episodic/semantic/relationship memories, and private `TacticalContextHysteresis` window so Modal `HEAV3NS-FLOW` FP8 KV prefix caching never thrashes across characters.
  - **Strict Epistemic Isolation & SHA-256 Per-Lane Chains (`G177`/`G179`):** Separate hash-chained lanes (`PublicWitnessed`, `PrivateWhisper`, `InnerMonologue`, `EpisodicVault`) guarantee zero cross-persona telepathy—whispers enter ONLY sender & recipient silos, and `InnerMonologue` never leaks.
  - **Zero-Trust `TITAN-FIREWALL` Memory Guard & 5-Tier Padded Room Containment Ladder (`G69`/`G180`):** Blocks ChatML prompt-injection delimiters and Trojan Source bidirectional Unicode before any overheard text enters a character's memory, automatically escalating repeat violations along `Nominal → Monitored → Restricted → Quarantined → Frozen` (`PaddedRoomManager`) with silent hold enforcement and operator-audited quarantine release.
  - **8-Shard `GLXB` v2 Compressed Character Context Pools (`G119`–`G126`):** Consolidated episodic memories and auto-rolled `LUMI-CONTEXT/1` checkpoints spill into per-character deterministic FNV-1a zlib-compressed `.jsonb` shards (`0` plain `.json` on disk) with SHA-256 verification, anchor-aware archive recall (zero long-session amnesia), and bounded TTL/byte sweeping.
  - **Auto-Rolling Narrative Phases & Milestones (`G51`–`G58`):** Structured 4-phase emergent story arcs (`Arrival` → `Secrets & Whispers` → `Fate Twist & GLXB Archival` → `Chronicle Closeout`) with bounded remediation passes, exit-gate evidence, and automatic `LUMI-CONTEXT/1` checkpoint pinning across every participating character's `GLXB` v2 shard pool.

---

## 5-Zone Joyzoning Architecture

Enforced in [`stability.config.json`](file:///Users/bozoegg/Desktop/HEAV3NS-PLAYER/stability.config.json) and verified by [`tests/joyzoning_and_invariants.rs`](file:///Users/bozoegg/Desktop/HEAV3NS-PLAYER/tests/joyzoning_and_invariants.rs) and `heav3ns-flow joy check`:

```text
PERSONAS & PLUMBING (0% I/O, 0 .unwrap())
  src/personas/
    blueprint.rs (PersonaBlueprint, BehavioralPriors, SpeechRegister, PersonaSpawnOptions)
    factory.rs   (IPersonaFactory, PersonaBuilder, PersonaFactoryRegistry, CohortFactory)
    heroes/      (elsword.rs, aisha.rs, rena.rs, raven.rs, eve.rs, chung.rs, ara.rs, elesis.rs)
  src/plumbing/
    crc32 · binary_wal_codec (HPLR v1) · context_hysteresis (4-anchor KV fold)
    world_atlas (15-world Elrios chain) · social_rail_math · roleplay_catalog
    emergence_math (Jaccard novelty & Emergence Index)
    │
    ▼
DOMAIN (0% I/O, 0 .unwrap())
  harness_types · persona_types · observation_types · action_types
  native_types · replay_types · errors · interfaces (I* trait ports)
    │
    ▼
INFRASTRUCTURE
  living_world_env (multi-persona elsword-client-core town/story sandbox)
  flow_gateway_client (Modal & local HEAV3NS-FLOW multi-model + vision + KV chain)
  knc_protocol_driver (authentic KNC SA handshake + Chat/Whisper + UDP town pose)
  micro_spatial_adapter (SpatialInteractionEngine, CUA, Rewind CAS, MemoryStore, LoopBreaker)
  binary_replay_ledger (CRC32 WAL, 0 plain .json) · micro_telemetry_sink (RLVR)
    │
    ▼
CORE (0% I/O, 0 .unwrap())
  social_reflex (60 Hz peaceful spacing + 0ms Human Override)
  social_legion (4-Scout Parallel Social Context Legion)
  pencil_preview (SessionVfs dry-run lexical novelty & pose preview)
  cua_settlement (canonical dedup, stale som_id halt, StateDeltaProof)
  strategy_planner · scenario_presets · harness_orchestrator · flight_suite (RP-01..RP-10)
    │
    ▼
UI
  cli · http_api (Axum Control Plane) · mcp_server (10 Native MCP tools) · stdio_worker
  bridge/client-telemetry-probe.js · bridge/heav3ns-player-bridge.mjs
```

---

## Quick Start

### 1. Run Preflight Doctor (`PD-01..PD-06`) & Roleplay Flight Suite (`RP-01..RP-10`)
```bash
cargo run -- doctor
cargo run -- flight
```

### 2. Observe a Multi-Model Emergent Roleplay Scene (Custom or Curated Cohort)
```bash
# Custom multi-model cast:
cargo run -- scene \
  --story tpl_velder_shadows \
  --personas aisha,raven,eve,elesis \
  --models meta-models/Muse-Glimmer-1.5-30B-NVFP4,claude-sonnet-4,meta-models/Muse-Glimmer-1.5-30B-NVFP4,gpt-4o \
  --rounds 8 \
  --say "The bell tower in Velder just chimed thirteen times—did anyone else count that?"

# Model-Mirror Experiment (identical Aisha & Raven DNA under two distinct LLMs) with readable theater transcript:
cargo run -- scene \
  --story tpl_hamel_fountain \
  --cohort model_mirror_experiment \
  --models claude-sonnet-4 \
  --rounds 8 \
  --transcript
```

### Expanding the Cast (`src/personas/`)
- **Add a New Hero / Inhabitant Module:** Drop a new file into [`src/personas/heroes/`](file:///Users/bozoegg/Desktop/HEAV3NS-PLAYER/src/personas/heroes) implementing `IPersonaFactory` (with its own `BehavioralPriors` and `SpeechRegister`) and register it in [`heroes/mod.rs`](file:///Users/bozoegg/Desktop/HEAV3NS-PLAYER/src/personas/heroes/mod.rs).
- **Build Custom OCs Dynamically:** Use `PersonaBuilder::new("bard_lumen", "Lumen", "rena")...build_factory()` and register it at runtime with `PersonaFactoryRegistry::register(...)` or `PlayerHarness::register_persona_factory(...)`, or spawn variants via `POST /v1/player/personas/spawn`.

### 3. Connect to Modal `HEAV3NS-FLOW` (`Muse-Glimmer-1.5-30B-NVFP4`)
```bash
export HEAV3NS_FLOW_MODAL_URL="https://<workspace>--heav3ns-flow-muse-glimmer-serve.modal.run"
export HEAV3NS_FLOW_API_KEY="<optional-bearer-token>"
export HEAV3NS_FLOW_MODEL="meta-models/Muse-Glimmer-1.5-30B-NVFP4"
# Optional Modal proxy auth headers if endpoint requires them:
# export MODAL_KEY="..."
# export MODAL_SECRET="..."

cargo run -- modal-warmup
cargo run -- modal-status
```

### 4. Inspect Cast, Stories, Routes, Social Legion, Pencil Preview & KNC Social Wire
```bash
cargo run -- personas
cargo run -- stories
cargo run -- route --from ruben_village --to hamel_village
cargo run -- legion --hero aisha --story tpl_velder_shadows
cargo run -- preview --hero aisha --say "The Hamel canals hum softly under starlight." --pose stargaze
cargo run -- knc-check
cargo run -- bench --scenes 4 --rounds 6
cargo run -- audit --data-dir .heav3ns-player-data/flight
```

### 5. Live `HEAV3NS-CLIENT` Browser Inhabitation Bridge
1. Start the Axum control plane:
   ```bash
   cargo run -- serve --addr 127.0.0.1:8788
   ```
2. Launch the peaceful live browser bridge against your running `HEAV3NS-CLIENT` dev server:
   ```bash
   node bridge/heav3ns-player-bridge.mjs \
     --client-url http://127.0.0.1:5173 \
     --player-url http://127.0.0.1:8788 \
     --hero aisha \
     --vision-fps 1
   ```
   The bridge injects `bridge/client-telemetry-probe.js`, streams peaceful town poses, nearby inhabitants, `#chat-log` history, and WebGL2 frames to `HEAV3NS-PLAYER`, dispatches in-character chat/emotes/whispers/poses/world travel, and surfaces an unobtrusive Persona Cockpit HUD Pill with instant 0ms Human Override (`Escape` or any keyboard input).

### 6. Native MCP Server (`heav3ns-player mcp`)
Expose all 17 roleplay, cognitive silo, `GLXB` v2 context pool, Padded Room containment, Auto-Rolling Phase, World Chronicle Blackboard, and Silo Disaster Recovery tools directly over JSON-RPC 2.0 stdio:
```bash
cargo run -- mcp
```
Tools: `world_status`, `list_personas_and_stories`, `run_emergent_scene`, `consult_social_legion`, `preview_roleplay_draft`, `plan_world_route`, `roll_fate_dice`, `verify_knc_social_wire`, `set_roleplay_posture`, `modal_warmup`, `inspect_character_silos`, `verify_silo_isolation`, `query_character_context_pool`, `govern_silo_containment`, `auto_roll_narrative_phases`, `world_chronicle_blackboard`, `silo_disaster_recovery`.

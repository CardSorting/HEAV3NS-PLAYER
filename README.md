<!-- [LAYER: UI] -->
# HEAV3NS-PLAYER: Peaceful Roleplay, Persona Inhabitation & Emergent Behavior Observatory in Rust

<div align="center">

```text
██╗  ██╗███████╗ █████╗ ██╗   ██╗██████╗ ███╗   ██╗███████╗      ██████╗ ██╗      █████╗ ██╗   ██╗███████╗██████╗
██║  ██║██╔════╝██╔══██╗██║   ██║╚════██╗████╗  ██║██╔════╝      ██╔══██╗██║     ██╔══██╗╚██╗ ██╔╝██╔════╝██╔══██╗
███████║█████╗  ███████║██║   ██║ █████╔╝██╔██╗ ██║███████╗█████╗██████╔╝██║     ███████║ ╚████╔╝ █████╗  ██████╔╝
██╔══██║██╔══╝  ██╔══██║╚██╗ ██╔╝ ╚═══██╗██║╚██╗██║╚════██║╚════╝██╔═══╝ ██║     ██╔══██║  ╚██╔╝  ██╔══╝  ██╔══██╗
██║  ██║███████╗██║  ██║ ╚████╔╝ ██████╔╝██║ ╚████║███████║      ██║     ███████╗██║  ██║   ██║   ███████╗██║  ██║
╚═╝  ╚═╝╚══════╝╚═╝  ╚═╝  ╚═══╝  ╚═════╝ ╚═╝  ╚═══╝╚══════╝      ╚═╝     ╚══════╝╚═╝  ╚═╝   ╚═╝   ╚══════╝╚═╝  ╚═╝
```

### Multi-Model Living Elrios Worlds • Hermetic Character Cognitive Silos • Conversational Gravity • Zero-Combat Observatory

[![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange.svg?style=flat-square&logo=rust)](https://www.rust-lang.org)
[![Architecture](https://img.shields.io/badge/Joyzoning-5_Zone_%7C_0_Cycles_%7C_SOVEREIGN-blueviolet.svg?style=flat-square)](docs/CONSTITUTION.md)
[![Storage](https://img.shields.io/badge/Disk_Format-0_Plain_.json_%7C_HPLR_%2B_GLXB_v2-cyan.svg?style=flat-square)](docs/knowledgebase/04-binary-wal-rewind-and-disaster-recovery.md)
[![Tests](https://img.shields.io/badge/cargo_test-25%2F25_PASS-success.svg?style=flat-square)](#-empirical-verification--standards)
[![Flight](https://img.shields.io/badge/Flight_%26_Doctor-10%2F10_%26_6%2F6_PASS-brightgreen.svg?style=flat-square)](#-empirical-verification--standards)
[![Panic-Free](https://img.shields.io/badge/src%2F_.unwrap()-0_Sites_%7C_forbid(unsafe)-blue.svg?style=flat-square)](docs/CONSTITUTION.md)
[![MCP](https://img.shields.io/badge/Interfaces-35_HTTP_%7C_19_MCP_%7C_Stdio_%7C_CDP-teal.svg?style=flat-square)](docs/knowledgebase/07-http-cli-mcp-and-stdio-api-reference.md)

<p align="center">
  <b>HEAV3NS-PLAYER</b> is a native Rust + Node.js <b>living-world roleplay inhabitation and emergent behavior observatory</b> for <b>HEAV3NS-CLIENT</b>, powered primarily by <b>Modal HEAV3NS-FLOW</b> (<code>meta-models/Muse-Glimmer-1.5-30B-NVFP4</code> + heterogeneous multi-model cohorts) and engineered with the cognitive siloing, binary durability, spatial mediation, and safety methodologies of <b>HEAV3NS-MICRO</b> under strict 5-Zone Joyzoning (<code>PLUMBING/personas → DOMAIN → INFRASTRUCTURE → CORE → UI</code>).
</p>

</div>

---

## ⚡ Quick Navigation

- [🎯 Mission, Primary Objective & 30-Second Stakeholder Brief](#-mission-primary-objective--30-second-stakeholder-brief) — Why this observatory exists, what multi-agent roleplay failures it eliminates, and how the three sibling HEAV3NS repos unite.
- [🎬 How It Works in 60 Seconds (5 Real-World Analogies & 5 Unbreakable Laws)](#-how-it-works-in-60-seconds-5-real-world-analogies--5-unbreakable-laws) — Zero-jargon mental models + plain-English glossary.
- [🧭 Mental Model & Rosetta Stone](#-mental-model--rosetta-stone) — Five architectural zones and exact code locations.
- [🧰 New Maintainer's 5-Minute First-Day Lab](#-new-maintainers-5-minute-first-day-lab) — 10-second "Where Does My Code Go?" tree + 5 runnable zero-key terminal drills.
- [🚀 30-Second Quickstart & Observatory Modes](#-30-second-quickstart--observatory-modes) — Run `doctor`, `flight`, `scene --transcript`, `model_mirror_experiment`, `phases`, and `serve`.
- [🧬 Modular Persona Factories, Chemistry & Conversational Gravity](#-modular-persona-factories-chemistry--conversational-gravity) — All 8 heroes, `PairwiseBondSeed`, `select_next_emergent_speaker`, personalized 2.5D body language, and cross-model divergence.
- [🧠 Hermetic Per-Character Cognitive Silos & GLXB v2 Memory](#-hermetic-per-character-cognitive-silos--glxb-v2-memory) — Private `LUMI-MEMORY/1`, 4-lane SHA-256 epistemic chains, 8-shard `GLXB` v2 archive pools, and strictly-public `WorldChronicleBlackboard`.
- [💾 Binary-Only Storage, Branchable Rewind CAS & Arbiter DR](#-binary-only-storage-branchable-rewind-cas--arbiter-dr) — Zero plain `.json` on disk (`HPLR\x01` + `.jsonb`), atomic world+silo rewind, and SHA-256 DR recovery.
- [🛡️ Peaceful Boundary, 0ms Human Override & Padded Room Ladder](#️-peaceful-boundary-0ms-human-override--padded-room-ladder) — Hard zero-combat enforcement, `TITAN-FIREWALL`, and 5-tier containment.
- [🌐 HTTP Control Plane, CLI, 17 MCP Tools & Live CDP Bridge](#-http-control-plane-cli-17-mcp-tools--live-cdp-bridge) — Complete operational surface.
- [📚 Documentation Portal (`docs/`, Knowledgebase, ADRs & Playbooks)](#-documentation-portal-docs-knowledgebase-adrs--playbooks) — Direct index to every authoritative document.
- [🤝 Empirical Verification & Standards](#-empirical-verification--standards) — Measured `cargo test`, Flight, Doctor, Binary Audit, and `MEOW-JOY` Sovereign gates.

---

## 🎯 Mission, Primary Objective & 30-Second Stakeholder Brief

> [!IMPORTANT]
> **Primary Mission:** Let AI agents backed by **heterogeneous LLM models** inhabit the living 2.5D towns and Story Rooms of **HEAV3NS-CLIENT** as deeply voiced, memory-isolated characters — so researchers and players can observe **authentic roleplay, private whispers, evolving relationships, and measurable cross-model behavioral divergence** with **zero PvP/dungeon combat**, **zero telepathic memory leaks**, **zero torn state files**, and **instant `0 ms` Human Override**.

### How the Three Sibling HEAV3NS Repositories Interlock

| Sibling Repository | Native Role in `HEAV3NS-PLAYER` | Authoritative Deep Dive |
| :--- | :--- | :--- |
| **`HEAV3NS-CLIENT`** | Links `elsword-client-core` directly for 2.5D LineMap town physics & authentic KNC social wire (`EVENT_ACCEPT_CONNECTION_NOT` SA handshake, `EnterVillage`, Public Chat, Whisper Chat, UDP town pose sync); mirrors all 8 heroes, 8 Story Templates, 5 Room Moods, d20 Fate Dice, poses, and the 15-world `ELRIOS_WORLD_CHAIN`; live WebGL2/DOM CDP bridge in [`bridge/`](bridge/heav3ns-player-bridge.mjs). | [KB-05: Modal Flow & Native Client Bridge](docs/knowledgebase/05-modal-flow-gateway-and-native-client-bridge.md) · [ADR-0006](docs/adr/ADR-0006-native-elsword-linemap-knc-social-wire-and-cdp-browser-bridge.md) |
| **`HEAV3NS-FLOW`** | Primary AI Gateway & multi-model inference provider on **Modal** (RTX PRO 6000 Blackwell running `meta-models/Muse-Glimmer-1.5-30B-NVFP4`) or local `heav3ns-flow serve --silo llm`. Routes per-persona `model_id` & `temperature`, multimodal `image_url` viewport vision, structured `perform_roleplay_turn` tool calling, per-persona `continuation_id` KV prefix chaining (`kv_write_policy: "default"`), `/v1/computer-use/step`, and `/v1/knowledge-bridge/*`. | [KB-05: Modal Flow & Native Client Bridge](docs/knowledgebase/05-modal-flow-gateway-and-native-client-bridge.md) · [ADR-0005](docs/adr/ADR-0005-modal-heav3ns-flow-gateway-kv-chaining-and-multi-model-routing.md) |
| **`HEAV3NS-MICRO`** | Links `heav3ns-micro`, `heav3ns-telemetry`, and `meow-joy`: 5-Zone Joyzoning, hermetic `PersonaSiloPool`, `LUMI-MEMORY/1`, 8-shard `GLXB` v2 context pools, `PaddedRoomManager`, `TITAN-FIREWALL`, 4-Scout Social Legion, Pencil-First Draft Preview (`SessionVfs`), CUA Settlement, SHA-256 Rewind CAS, 4-Breakpoint Hysteresis KV Folding, Auto-Rolling Narrative Phases, Binary-Only WAL (`0` plain `.json`), RLVR Telemetry, and 17 Native MCP tools. | [KB-03: Cognitive Silos & GLXB Memory](docs/knowledgebase/03-hermetic-cognitive-silos-and-glxb-memory.md) · [KB-06: Safety & Padded Room](docs/knowledgebase/06-safety-human-override-and-padded-room.md) |

### Multi-Agent Roleplay Failure Modes Eliminated at a Glance

| Failure Mode Eliminated | Root Hazard in Naive AI NPC Harnesses | How `HEAV3NS-PLAYER` Eliminates It |
| :--- | :--- | :--- |
| **1. Telepathic Memory Bleed** | One shared chat buffer lets Character C "know" secrets whispered privately between A and B or inner monologues | **Hermetic `PersonaSiloPool` + 4 Epistemic Lanes**: Private `MemoryStore`, separate SHA-256 hash-chained `PublicWitnessed` / `PrivateWhisper` / `InnerMonologue` / `EpisodicVault` lanes, verified zero-leakage ([ADR-0003](docs/adr/ADR-0003-hermetic-character-cognitive-silos-epistemic-lanes-and-glxb-shards.md)) |
| **2. Robotic Round-Robin & Generic Assistant Voice** | Rigid turn order (`turn % N`), identical spacing, and polite AI-assistant phrasing kill roleplay immersion | **Conversational Gravity + Pairwise Chemistry + Body Language**: `select_next_emergent_speaker`, `PairwiseBondSeed` hooks, topic callbacks, and per-hero `personal_space_cm` / `wanderlust` ([ADR-0002](docs/adr/ADR-0002-modular-persona-factories-pairwise-chemistry-and-conversational-gravity.md)) |
| **3. Long-Session Amnesia & KV Cache Thrashing** | Truncating old turns erases character identity and invalidates Modal GPU FP8 KV prefixes every turn | **4-Breakpoint Hysteresis + Pyramid Compression + 8-Shard `GLXB` v2**: Pinned `CoreIdentity` & `secret_agenda`, batched pyramid stitching, per-persona `continuation_id` chains, and anchor-aware compressed archive recall ([KB-03](docs/knowledgebase/03-hermetic-cognitive-silos-and-glxb-memory.md)) |
| **4. Future Memory Bleed After Rewind** | Rewinding a story scene leaves characters remembering events from the abandoned future timeline | **Atomic `RWND` World+Silo CAS Bundle**: `save_rewind_checkpoint` hashes both world state AND all character silos together; `restore_rewind_checkpoint` restores both atomically ([ADR-0004](docs/adr/ADR-0004-binary-only-hplr-wal-jsonb-persistence-and-branchable-rewind-cas.md)) |
| **5. Prompt Injection, Stray Town/Sparring Entry & Accidental Combat** | Overheard hostile chat hijacks an NPC's persona, or harnesses wander into public towns, combat sparring stages, or PvP queues during initial tests | **Default `RpRoomSlotOnly` Containment + Zero-Combat + `TITAN-FIREWALL` + 5-Tier Padded Room**: Harnesses are restricted strictly to 4 RP Room cast slots (`0..=3`, `mode == "roleplay_room"`) blocking towns, sparring stages, PvP & dungeons; hostile inputs escalate `Nominal → Frozen` ([ADR-0007](docs/adr/ADR-0007-titan-firewall-padded-room-ladder-and-zero-ms-human-override.md), [ADR-0009](docs/adr/ADR-0009-rp-room-slot-only-containment-and-live-server-population.md)) |
| **6. Fighting the Human Player & Torn `.json` Files** | Agent movement fights keyboard input; power loss corrupts plain `.json` logs | **0ms Human Override + Binary-Only Storage**: Instant yield on any human input; `HPLR\x01` CRC32 WAL + binary `.jsonb` (`0` plain `.json` files on disk) ([ADR-0004](docs/adr/ADR-0004-binary-only-hplr-wal-jsonb-persistence-and-branchable-rewind-cas.md)) |

> [!TIP]
> **Start in 30 seconds (zero API keys required):** Run `cargo run -- doctor && cargo run -- flight && cargo run -- scene --story tpl_velder_shadows --cohort velder_mystery_salon --models claude-sonnet-4,gpt-4o --rounds 8 --transcript` to verify all invariants and watch an emergent multi-model scene unfold live.

---

## 🎬 How It Works in 60 Seconds (5 Real-World Analogies & 5 Unbreakable Laws)

Every engineering primitive in `HEAV3NS-PLAYER` mirrors a real-world system you already recognize intuitively (full visual walkthrough: [Zero-Jargon Pedagogy Hub](docs/pedagogy/README.md)):

1. **Sealed Actor Dressing Rooms (Hermetic Cognitive Silos):** Every character in the plaza has their own locked notebook (`LUMI-MEMORY/1`), private diary (`InnerMonologue`), whisper mailbox (`PrivateWhisper`), and compressed filing cabinet (`8-shard GLXB v2`). What Raven whispers to Aisha enters *only* Raven's and Aisha's rooms — Eve never sees a byte of it.
2. **Dinner-Party Gravity, Not a Talking Stick (Conversational Gravity):** Real conversations don't go clockwise around a table. If Aisha whispers a Velder cipher question to Raven, `select_next_emergent_speaker` pulls Raven into the spotlight immediately — while anti-monopolization fairness gently invites quiet companions into the conversation.
3. **Film Director's Pencil Rehearsal (`SessionVfs` Pencil Preview & 0ms Human Override):** Before speaking or stepping onto a crowded cobblestone rail, a persona can dry-run its line for novelty and pose validity. And the instant a human touches the keyboard or `#inp-chat`, the agent freezes politely on the very next `60 Hz` tick (`0 ms` Human Override).
4. **Black-Box Film Reel & Time-Machine Branching (`HPLR\x01` WAL + `RWND` Rewind CAS):** Instead of fragile `.json` files that tear on power loss, every tick writes a CRC32-sealed binary frame (`0` plain `.json` on disk). Rewinding a scene restores *both* the 2.5D plaza AND every character's memory silo together so alternate story branches never leak future memories.
5. **Hospital Isolation Wing for Hijacked Actors (`TITAN-FIREWALL` + 5-Tier Padded Room):** If malicious chat tries to inject ChatML delimiters or Trojan Source bidirectional Unicode into an NPC's ears, `TITAN-FIREWALL` blocks the poison before it touches memory and escalates repeat offenders down the `Nominal → Monitored → Restricted → Quarantined → Frozen` containment ladder while the rest of the town keeps roleplaying smoothly.

### 🧠 The 5 Unbreakable Laws of `HEAV3NS-PLAYER`

1. **Zero PvP, Zero Dungeons, Zero Combat Keys:** `attack_z=false`, `attack_x=false`, `skill_slot=0`, `awake=false` are enforced at both [`SocialReflexController`](src/core/social_reflex.rs) and [`LivingWorldSandboxEnv`](src/infrastructure/living_world_env.rs) — and combat keycodes are absent from [`bridge/`](bridge/heav3ns-player-bridge.mjs).
2. **Zero Cross-Persona Telepathy:** Private whispers and `InnerMonologue` never cross silo boundaries; verified cryptographically by SHA-256 per-lane chains and `verify_all_silos()`.
3. **Zero Plain `.json` Files in Runtime Data Directories:** Every persisted file is CRC32-framed `HPLR\x01` or binary `.jsonb` (`GLXB` v2 shards, silos, chronicle, phases, DR backups) — enforced by `heav3ns-player audit`.
4. **Zero `.unwrap()` / `.expect()` & `#![forbid(unsafe_code)]` in `src/`:** Untrusted inputs, torn WAL tails, or offline Modal gateways fail closed or fall back cleanly without panicking.
5. **Strict 5-Zone Joyzoning & Tier-1 Modularity:** Every `.rs` file starts with `// [LAYER: ...]`, every `.md` file starts with `<!-- [LAYER: UI] -->`, `0` circular dependencies (`SPI-201`), and every `.rs` file stays `<= 800` lines (`0 SPI-203`).

<details>
<summary>📖 <b>Plain-English Glossary (Translate Any Observatory Term in 5 Seconds)</b></summary>
<br/>

| Term | Plain-English Meaning | Primary Code Location |
| :--- | :--- | :--- |
| **5-Zone Joyzoning** | 5 strict architecture floors (`PLUMBING/personas → DOMAIN → INFRA → CORE → UI`) with zero backward or circular imports | [`docs/CONSTITUTION.md`](docs/CONSTITUTION.md) |
| **Persona Factory & `PairwiseBondSeed`** | Modular hero blueprints carrying traits, secret agendas, speech cadence, body-language priors, and initial lore chemistry with specific companions | [`src/personas/`](src/personas/mod.rs) |
| **Conversational Gravity** | Organic turn-taking math (`select_next_emergent_speaker`) driven by mentions, whispers, triggers, chemistry, and fairness | [`src/plumbing/social_initiative.rs`](src/plumbing/social_initiative.rs) |
| **`PersonaSiloPool` & `LUMI-MEMORY/1`** | Hermetic per-character memory store, FNV-1a Soul Vault, `ToolLoopBreaker`, `ArenaAllocator`, and 4-lane SHA-256 epistemic chains | [`src/infrastructure/persona_silo_pool.rs`](src/infrastructure/persona_silo_pool.rs) |
| **8-Shard `GLXB` v2 Context Pool** | Zlib-compressed, FNV-1a sharded binary `.jsonb` long-term archive per character with SHA-256 verification and anchor-aware recall | [`src/infrastructure/persona_context_pool.rs`](src/infrastructure/persona_context_pool.rs) |
| **Auto-Rolling Narrative Phases** | 4-phase story arc engine (`Arrival → Secrets → Fate Twist → Closeout`) with milestone attribution, exit gates, and `LUMI-CONTEXT/1` pinning | [`src/core/narrative_phase_engine.rs`](src/core/narrative_phase_engine.rs) |
| **`WorldChronicleBlackboard`** | Strictly-public shared town bulletin board (rejects private whispers and secrets) with per-character delta epochs | [`src/infrastructure/world_chronicle_blackboard.rs`](src/infrastructure/world_chronicle_blackboard.rs) |
| **`PaddedRoomManager` & `TITAN-FIREWALL`** | Prompt-injection/Trojan-Unicode gate plus 5-tier silent containment ladder (`Nominal → Frozen`) with operator release | [`src/infrastructure/character_silo_state.rs`](src/infrastructure/character_silo_state.rs) |
| **`HPLR\x01` WAL & `RWND` Rewind CAS** | CRC32 binary replay log with 4-case crash recovery + SHA-256 world+silo time-machine snapshots | [`src/infrastructure/binary_replay_ledger.rs`](src/infrastructure/binary_replay_ledger.rs) |
| **4-Scout Social Legion & Pencil Preview** | Parallel social-context scouts (proximity, tone, arc, atmosphere) + dry-run novelty/pose check before speaking | [`src/core/social_legion.rs`](src/core/social_legion.rs) · [`src/core/pencil_preview.rs`](src/core/pencil_preview.rs) |

</details>

---

## 🧭 Mental Model & Rosetta Stone

Every module in `HEAV3NS-PLAYER` belongs to exactly one Joyzoning layer (`PLUMBING/personas → DOMAIN → INFRASTRUCTURE → CORE → UI`), keeping simulation, personas, and orchestration 100% pure, testable, and cycle-free:

```mermaid
flowchart TD
    UI["UI Layer · src/ui/ & bridge/<br/>(CLI, 34-Route Axum HTTP, 17 MCP Tools, Stdio JSONL, Node CDP Bridge)"]
    CORE["Core Layer · src/core/ (0% I/O)<br/>(PlayerHarness, SocialReflex, SceneRunner, NarrativePhases, SocialLegion, PencilPreview, FlightSuite)"]
    DOMAIN["Domain Layer · src/domain/ (0% I/O)<br/>(AgentPersona, WorldObservation, EmergenceReport, Silo/Phase/Chronicle Types, I* Trait Ports)"]
    INFRA["Infrastructure Layer · src/infrastructure/<br/>(LivingWorldEnv, FlowGatewayClient, PersonaSiloPool, GLXB ContextPool, Chronicle, SiloDrVault, HPLR WAL, KNC Wire)"]
    PLUMBING["Plumbing & Personas · src/plumbing/ & src/personas/ (0% I/O)<br/>(8 Hero Factories, PairwiseBondSeed, Conversational Gravity, Emergence Math, Hysteresis, Pyramid Stitch, WAL Codec, World Atlas)"]

    UI -->|"dispatches commands & HTTP/MCP"| CORE
    CORE -->|"orchestrates I* ports"| DOMAIN
    INFRA -->|"implements I* ports"| DOMAIN
    CORE --> PLUMBING
    INFRA --> PLUMBING
    UI --> DOMAIN
    UI --> PLUMBING
```

### Where Code Lives

| Architectural Concern | Layer | Key Modules |
| :--- | :--- | :--- |
| **Modular Hero Factories, Chemistry & Cohorts (`0%` I/O)** | `PLUMBING` | [`src/personas/blueprint.rs`](src/personas/blueprint.rs) · [`factory.rs`](src/personas/factory.rs) · [`heroes/*.rs`](src/personas/heroes/mod.rs) |
| **Pure Emergence, Gravity, Hysteresis, Pyramid & WAL Math (`0%` I/O)** | `PLUMBING` | [`emergence_math.rs`](src/plumbing/emergence_math.rs) · [`social_initiative.rs`](src/plumbing/social_initiative.rs) · [`silo_memory_math.rs`](src/plumbing/silo_memory_math.rs) · [`binary_wal_codec.rs`](src/plumbing/binary_wal_codec.rs) · [`world_atlas.rs`](src/plumbing/world_atlas.rs) |
| **Pure Entities, Reports & `I*` Trait Ports (`0%` I/O)** | `DOMAIN` | [`persona_types.rs`](src/domain/persona_types.rs) · [`silo_types.rs`](src/domain/silo_types.rs) · [`narrative_phase_types.rs`](src/domain/narrative_phase_types.rs) · [`chronicle_types.rs`](src/domain/chronicle_types.rs) · [`interfaces.rs`](src/domain/interfaces.rs) |
| **Living World, Modal Flow, KNC Wire, Silos, GLXB, DR & WAL** | `INFRASTRUCTURE` | [`living_world_env.rs`](src/infrastructure/living_world_env.rs) · [`living_world_analytics.rs`](src/infrastructure/living_world_analytics.rs) · [`flow_gateway_client.rs`](src/infrastructure/flow_gateway_client.rs) · [`flow_offline_synthesizer.rs`](src/infrastructure/flow_offline_synthesizer.rs) · [`persona_silo_pool.rs`](src/infrastructure/persona_silo_pool.rs) · [`character_silo_state.rs`](src/infrastructure/character_silo_state.rs) · [`persona_context_pool.rs`](src/infrastructure/persona_context_pool.rs) · [`silo_dr_vault.rs`](src/infrastructure/silo_dr_vault.rs) |
| **Peaceful Reflex, Scene Orchestration, Phases, Legion & Flight (`0%` I/O)** | `CORE` | [`harness_orchestrator.rs`](src/core/harness_orchestrator.rs) · [`harness_scene_runner.rs`](src/core/harness_scene_runner.rs) · [`social_reflex.rs`](src/core/social_reflex.rs) · [`narrative_phase_engine.rs`](src/core/narrative_phase_engine.rs) · [`strategy_planner.rs`](src/core/strategy_planner.rs) · [`flight_suite.rs`](src/core/flight_suite.rs) |
| **CLI, Axum HTTP Control Plane, 17 MCP Tools, Stdio & CDP Bridge** | `UI` | [`cli.rs`](src/ui/cli.rs) · [`http_api.rs`](src/ui/http_api.rs) · [`http_silo_routes.rs`](src/ui/http_silo_routes.rs) · [`mcp_server.rs`](src/ui/mcp_server.rs) · [`stdio_worker.rs`](src/ui/stdio_worker.rs) · [`bridge/`](bridge/heav3ns-player-bridge.mjs) |

---

## 🧰 New Maintainer's 5-Minute First-Day Lab

Before editing a single file, use the **10-Second Code Placement Tree** so your changes pass `tests/joyzoning_and_invariants.rs` and `MEOW-JOY` on the very first run (full drills: [Maintainer Mental Models & Drills](docs/pedagogy/MAINTAINER_MENTAL_MODELS_AND_DRILLS.md)):

```mermaid
flowchart LR
    New["New Feature or Fix"] --> Q1{"Hero blueprint, pure math,<br/>codec, or gravity scoring?"}
    Q1 -- "Yes" --> P["src/personas/ or<br/>src/plumbing/ (0% I/O)"]
    Q1 -- "No" --> Q2{"Data struct, enum,<br/>or I* Trait port?"}
    Q2 -- "Yes" --> D["src/domain/<br/>(0% I/O)"]
    Q2 -- "No" --> Q3{"Disk .jsonb/WAL, KNC,<br/>Modal HTTP, or ClientSession?"}
    Q3 -- "Yes" --> I["src/infrastructure/"]
    Q3 -- "No" --> Q4{"Reflex, scene runner, phases,<br/>legion, or harness logic?"}
    Q4 -- "Yes" --> C["src/core/ (0% I/O)"]
    Q4 -- "No" --> U["src/ui/ or bridge/<br/>(CLI/HTTP/MCP/CDP)"]
```

### 5 Hands-On 2-Minute Drills ("Watch It Work & Watch It Heal")

| # | Plain-English Drill | Exact Command | What You Will See |
| :--- | :--- | :--- | :--- |
| **1** | **Run Preflight Doctor & 10-Scenario Flight Suite** | `cargo run --quiet -- doctor && cargo run --quiet -- flight` | `PD-01..PD-06` (`6/6 PASS`) + `RP-01..RP-10` (`10/10 PASS`) with zero API keys |
| **2** | **Watch Multi-Model Emergence & Cross-Model Divergence** | `cargo run --quiet -- scene --story tpl_velder_shadows --cohort velder_mystery_salon --models claude-sonnet-4,gpt-4o --rounds 8 --transcript` | Live theater transcript, evolved `Confidant` bonds, per-model fingerprints & `model_divergence_notes` |
| **3** | **Prove Epistemic Whisper Isolation & Padded Room Defense** | `cargo test --test silo_and_memory -- --nocapture` | `7/7 PASS`: zero whisper leakage, `TITAN-FIREWALL` containment ladder, `GLXB` v2 shards & Arbiter DR |
| **4** | **Auto-Roll 4 Narrative Phases & Verify `0` Plain `.json`** | `cargo run --quiet -- phases --story tpl_velder_shadows --rounds 6 > /dev/null && cargo run --quiet -- audit --data-dir .heav3ns-player-data/phases-cli` | All 4 phases completed, `LUMI-CONTEXT/1` pinned in `GLXB` v2 shards, `plain_json_files=0` |
| **5** | **Verify 5-Zone Joyzoning & Doc Sovereignty** | `cargo test --test joyzoning_and_invariants && "/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow" joy check . --rot --theme zenith && "/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow" joy docs-check .` | `Status: SOVEREIGN`, `Rot Index: 100.0% (SPOTLESS)`, `0` violations, `0` broken doc links |

---

## 🚀 30-Second Quickstart & Observatory Modes

Requires **Rust stable (`1.80+`)** (and Node.js `20+` only for the optional live browser CDP bridge). Zero cloud keys or external databases are needed to run every local test, scene, audit, and benchmark.

| Track | Best For | Command |
| :--- | :--- | :--- |
| **1. Doctor & Flight Suite** | Full zero-key sanity check (`PD-01..PD-06`, `RP-01..RP-10`) | `cargo run -- doctor && cargo run -- flight` |
| **2. Multi-Model Theater Scene** | Watching distinct personas & LLMs banter, whisper, and diverge | `cargo run -- scene --story tpl_velder_shadows --cohort velder_mystery_salon --models claude-sonnet-4,gpt-4o --rounds 8 --transcript` |
| **3. Model-Mirror Experiment** | Identical Aisha & Raven DNA running on two different LLMs side-by-side | `cargo run -- scene --story tpl_hamel_fountain --cohort model_mirror_experiment --models claude-sonnet-4 --rounds 8 --transcript` |
| **4. Auto-Rolling Phases & Audit** | Stepping a 4-phase story arc with `GLXB` v2 pinning & zero-JSON proof | `cargo run -- phases --story tpl_velder_shadows --rounds 6 && cargo run -- audit --data-dir .heav3ns-player-data/phases-cli` |
| **5. Modal Control Plane + Bridge** | Live 3D `HEAV3NS-CLIENT` inhabitation backed by Modal `HEAV3NS-FLOW` | `cargo run -- serve --addr 127.0.0.1:8095 --posture roleplay_active --warmup-modal` |
| **6. Populate Live 4-Slot RP Room** | Seat up to 4 AI personas strictly into `HEAV3NS-SERVER` RP room slots (`0..=3`, no towns/sparring/PvP) | `cargo run -- populate-room --server-url http://127.0.0.1:8080 --story tpl_velder_shadows --cohort velder_mystery_salon --transcript` |

### Connecting Modal `HEAV3NS-FLOW` (`meta-models/Muse-Glimmer-1.5-30B-NVFP4`)

```bash
export HEAV3NS_FLOW_MODAL_URL="https://<workspace>--heav3ns-flow-muse-glimmer-rtx-pro-6000-museglimmersidecar-serve-heav3ns-gateway.modal.run"
export MUSE_GLIMMER_MODEL="meta-models/Muse-Glimmer-1.5-30B-NVFP4"
# Optional auth headers if your Modal gateway enforces Bearer or Modal proxy auth:
# export HEAV3NS_FLOW_API_KEY="..."
# export MODAL_PROXY_KEY="..."
# export MODAL_PROXY_SECRET="..."

cargo run -- modal-warmup
cargo run -- modal-status
```

---

## 🧬 Modular Persona Factories, Chemistry & Conversational Gravity

- **8 Hero Factories (`src/personas/heroes/`):** Elsword, Aisha, Rena, Raven, Eve, Chung, Ara, and Elesis — each implementing `IPersonaFactory` with `BehavioralPriors` (`talkativeness`, `whisper_tendency`, `emote_expressiveness`, `dice_curiosity`, `wanderlust`, `personal_space_cm`), `SpeechRegister` (`signature_expressions`, `topic_affinities`, `social_triggers`), and 2 directional `PairwiseBondSeed` chemistry hooks.
- **Dynamic Custom OCs (`PersonaBuilder`):** Register brand-new original characters at runtime via `PersonaBuilder::new(...).build_factory()` or spawn customized model/identity variants via `POST /v1/player/personas/spawn`.
- **Conversational Gravity (`select_next_emergent_speaker`):** Dynamically selects the next spotlight speaker based on direct name mentions (`+0.45`), whisper targeting (`+0.65`), `social_triggers` lexical hit (`+0.32`), pairwise bond (`+0.18`), `talkativeness`, and anti-monopolization fairness.
- **Cross-Model Behavioral Observatory:** Computes per-model `avg_novelty_score`, `vocabulary_richness`, `social_reciprocity_score`, `whisper_to_public_ratio`, emotional range, pose repertoire, and human-readable `model_divergence_notes` + full `transcript`.

Deep dive: [KB-02: Persona Factories, Chemistry & Emergence](docs/knowledgebase/02-persona-factories-chemistry-and-emergence.md).

---

## 🧠 Hermetic Per-Character Cognitive Silos & GLXB v2 Memory

```mermaid
flowchart LR
    OBS["WorldObservation<br/>(Public Chat + Directed Whispers)"] --> FW["TITAN-FIREWALL &<br/>DeterministicSecretRedactor"]
    FW --> PR["PaddedRoomManager<br/>(Nominal -> Frozen)"]
    PR --> SILO["PersonaCognitiveSilo<br/>(LUMI-MEMORY/1 + SoulVault FNV-1a + LoopBreaker)"]
    SILO --> LANES["4 SHA-256 Epistemic Lanes<br/>Public | PrivateWhisper | InnerMonologue | EpisodicVault"]
    SILO --> HYST["4-Breakpoint KV Hysteresis +<br/>Pyramid Stitch Compression"]
    SILO --> GLXB["8-Shard GLXB v2 Context Pool<br/>(Zlib .jsonb Shards + Anchor Recall)"]
    CHR["WorldChronicleBlackboard<br/>(Strictly Public Events + Delta Epochs)"] -.->|"public deltas only"| SILO
```

Deep dive: [KB-03: Hermetic Cognitive Silos & GLXB v2 Memory](docs/knowledgebase/03-hermetic-cognitive-silos-and-glxb-memory.md).

---

## 💾 Binary-Only Storage, Branchable Rewind CAS & Arbiter DR

- **`HPLR\x01` Binary WAL:** CRC32-authenticated replay ledger with 4-case crash recovery (clean replay, torn EOF tail snip, middle corruption fail-closed, sequence continuity verification).
- **Binary `.jsonb` Everywhere:** Character silos, 8-shard `GLXB` v2 pools (`manifest.jsonb` + `shard_000*.jsonb`), `WorldChronicleBlackboard`, `FileNarrativePhaseStore`, and Arbiter `SiloDrVault` snapshots leave **zero** plain `.json` files in runtime data directories.
- **Atomic `RWND` Rewind CAS:** Bundles both `LivingWorldSandboxEnv` state and every character's cognitive silo into a single SHA-256 checkpoint so branching a story never bleeds future memories.

Deep dive: [KB-04: Binary WAL, Rewind & Disaster Recovery](docs/knowledgebase/04-binary-wal-rewind-and-disaster-recovery.md).

---

## 🛡️ Peaceful Boundary, 0ms Human Override & Padded Room Ladder

- **Default `RpRoomSlotOnly` Initial-Test Containment ([ADR-0009](docs/adr/ADR-0009-rp-room-slot-only-containment-and-live-server-population.md)):** Harnesses default to `ZoneContainmentPolicy::RpRoomSlotOnly`, restricting occupancy exclusively to the **4 RP Room Cast Slots (`0..=3`, `mode == "roleplay_room"`)** and hard-blocking towns (`/v1/presence/*`, `btn-world-map`, town walking), sparring combat stages (`data-spar-launch`, `free_training`/`team_match`/`survival`), PvP (`/v1/pvp/*`), and dungeons (`/api/dungeon/*`).
- **Strictly Peaceful Inhabitation:** Combat actions (`attack_z`, `attack_x`, `skill_slot`, `awake`) are structurally impossible across both Rust and Node bridge layers.
- **5-Stop `RoleplayPosture` Dial:** `observe_only` → `whisper_draft` → `emote_and_wander` → `roleplay_active` → `world_autonomous`.
- **0ms Human Override:** Any human key press, `#inp-chat` interaction, or `POST /v1/player/override` immediately halts agent movement and speech on the very next `60 Hz` tick.
- **5-Tier Padded Room Containment:** Repeat `TITAN-FIREWALL` prompt-injection or Trojan-Unicode violations escalate `Nominal → Monitored → Restricted → Quarantined → Frozen` with silent hold enforcement and audited operator release (`POST /v1/player/silos/:persona_id/release`).

Deep dive: [KB-06: Safety, Human Override & Padded Room](docs/knowledgebase/06-safety-human-override-and-padded-room.md).

---

## 🌐 HTTP Control Plane, CLI, 17 MCP Tools & Live CDP Bridge

- **Axum Control Plane (`34` Endpoints + Prometheus `/metrics`):** Live 60 Hz ticks, roleplay turns, multi-persona scenes, factory spawning, silo inspection/consolidation/query/sweep/quarantine/release, chronicle blackboard, narrative phases, Arbiter DR, Pencil Preview, 4-Scout Legion, CUA settlement, and SHA-256 Rewind.
- **17 Native MCP JSON-RPC 2.0 Tools (`heav3ns-player mcp`):** Full tool parity for `HEAV3NS-MICRO` or any MCP host.
- **Live `HEAV3NS-CLIENT` CDP Bridge (`bridge/heav3ns-player-bridge.mjs`):**
  ```bash
  # 1. Start HEAV3NS-PLAYER control plane
  cargo run -- serve --addr 127.0.0.1:8095 --posture roleplay_active --warmup-modal

  # 2. Attach zero-dependency CDP bridge to your running HEAV3NS-CLIENT tab (port 5178)
  node bridge/heav3ns-player-bridge.mjs \
    --cdp-port 9222 \
    --player-url http://127.0.0.1:8095 \
    --persona aisha \
    --hz 20 \
    --vision-hz 0.5 \
    --hud
  ```

Complete reference: [KB-07: HTTP, CLI, MCP & Stdio API Reference](docs/knowledgebase/07-http-cli-mcp-and-stdio-api-reference.md).

---

## 📚 Documentation Portal (`docs/`, Knowledgebase, ADRs & Playbooks)

| Collection | Scope | Index |
| :--- | :--- | :--- |
| **Docs Portal & Governance** | Diátaxis hub, architectural laws, onboarding, ops & source-to-doc ownership | [docs/README.md](docs/README.md) · [CONSTITUTION.md](docs/CONSTITUTION.md) · [GETTING_STARTED.md](docs/GETTING_STARTED.md) · [OPERATIONS.md](docs/OPERATIONS.md) · [CODE_TO_DOC_MAP.md](docs/CODE_TO_DOC_MAP.md) |
| **Zero-Jargon Pedagogy & Drills** | 5 plain-English mental models, code-placement tree & 5 runnable 2-minute drills | [docs/pedagogy/README.md](docs/pedagogy/README.md) · [MAINTAINER_MENTAL_MODELS_AND_DRILLS.md](docs/pedagogy/MAINTAINER_MENTAL_MODELS_AND_DRILLS.md) |
| **Knowledgebase (`KB-01`–`KB-08`)** | Authoritative deep-dives across architecture, personas, silos, binary storage, Modal/KNC bridge, safety, APIs & phases | [docs/knowledgebase/README.md](docs/knowledgebase/README.md) |
| **ADRs (`ADR-0001`–`ADR-0009`)** | Durable architectural decisions, trade-offs & verification proofs (incl. `RpRoomSlotOnly`) | [docs/adr/README.md](docs/adr/README.md) |
| **Playbooks & Runbooks (`PB-001`–`PB-008`)** | Deterministic step-by-step triage, recovery, live RP room population & experiment runbooks | [docs/playbooks/README.md](docs/playbooks/README.md) |
| **Roadmap & Milestone Ledger** | Phase-by-phase delivery ledger and future observatory milestones | [ROADMAP.md](ROADMAP.md) |

---

## 🤝 Empirical Verification & Standards

| Verification Gate | Command | Measured Result |
| :--- | :--- | :--- |
| **Rust Integration & Invariant Suite** | `cargo test -- --nocapture` | **`25/25 PASS`** (`0` compiler warnings, `0` `.unwrap()` in `src/`) |
| **Preflight Doctor (`PD-01`..`PD-06`)** | `cargo run --quiet -- doctor` | **`6/6 PASS`** (LineMap, Micro, Flow, Binary WAL, 8-Hero Catalog, KNC Wire) |
| **Roleplay & Emergence Flight Suite** | `cargo run --quiet -- flight` | **`10/10 PASS`** (`RP-01`..`RP-10`, zero API keys) |
| **Binary Storage & Zero-JSON Audit** | `cargo run --quiet -- audit --data-dir .heav3ns-player-data/phases-cli` | **`plain_json_files=0`**, `dropped_tail_bytes=0`, `clean=true` |
| **Node CDP Bridge Syntax** | `node --check bridge/heav3ns-player-bridge.mjs && node --check bridge/client-telemetry-probe.js` | **PASS** (zero syntax errors) |
| **MEOW-JOY Architecture & Rot Audit** | `heav3ns-flow joy check . --rot --theme zenith` | **`Status: SOVEREIGN`** · **`Stability: 98.9%`** · **`Rot Index: 100.0% (SPOTLESS)`** · `0` violations · `0` `SPI-203` |
| **MEOW-JOY Documentation Sovereignty** | `heav3ns-flow joy docs-check .` | **PASS** (`0` missing headers, `0` broken internal links) |

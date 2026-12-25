<!-- [LAYER: UI] -->
# KB-01: System Architecture & 5-Zone Joyzoning

**HEAV3NS-PLAYER** is a pure-Rust living-world roleplay inhabitation harness and emergent behavior observatory uniting three sibling projects — `HEAV3NS-CLIENT`, `HEAV3NS-FLOW`, and `HEAV3NS-MICRO` — under strict **5-Zone Joyzoning** and `#![forbid(unsafe_code)]`.

---

## 1. Five-Zone Layered Architecture

Every `.rs` file declares its zone on line 1 (`// [LAYER: <ZONE>]`) and obeys the downward dependency rules defined in [`stability.config.json`](../../stability.config.json):

```mermaid
flowchart LR
  subgraph UI ["UI Layer (src/ui/, bridge/)"]
    CLI["cli.rs"]
    HTTP["http_api.rs + http_silo_routes.rs + http_state.rs"]
    MCP["mcp_server.rs (17 Tools)"]
    STDIO["stdio_worker.rs"]
    CDP["bridge/heav3ns-player-bridge.mjs"]
  end

  subgraph CORE ["CORE Layer (src/core/ — 0% I/O)"]
    ORCH["PlayerHarness (harness_orchestrator.rs)"]
    SCENE["SceneRunner (harness_scene_runner.rs)"]
    REFLEX["SocialReflexController (60 Hz)"]
    PLAN["RoleplayStrategyPlanner"]
    PHASE["NarrativePhaseEngine"]
    LEGION["SocialLegion + PencilPreview + CuaSettlement"]
  end

  subgraph DOMAIN ["DOMAIN Layer (src/domain/ — 0% I/O)"]
    PORTS["I* Trait Ports (interfaces.rs)"]
    TYPES["Persona, Observation, Silo, Chronicle, Phase, Replay Types"]
  end

  subgraph INFRA ["INFRASTRUCTURE Layer (src/infrastructure/)"]
    WORLD["LivingWorldSandboxEnv + living_world_analytics.rs"]
    FLOW["FlowGatewayClient + flow_offline_synthesizer.rs"]
    SILOS["PersonaSiloPool + character_silo_state.rs + PersonaContextPool"]
    STORE["BinaryReplayLedger + WorldChronicleBlackboard + PhasePlanStore + SiloDrVault"]
    KNC["KncProtocolDriver + MicroSpatialAdapter + MicroTelemetrySink"]
  end

  subgraph PLUMB ["PLUMBING & PERSONAS (src/plumbing/, src/personas/ — 0% I/O)"]
    HEROES["8 Hero Factories + PersonaBuilder + CohortFactory"]
    MATH["SocialInitiative + EmergenceMath + SiloMemoryMath + Hysteresis + WAL Codec + WorldAtlas"]
  end

  UI --> CORE
  CORE --> DOMAIN
  INFRA --> DOMAIN
  CORE --> PLUMB
  INFRA --> PLUMB
```

---

## 2. Composition Root & Dependency Inversion (`I*` Trait Ports)

All concrete adapters are wired strictly at the composition root ([`src/lib.rs`](../../src/lib.rs) via `build_harness_stack`) and injected into `PlayerHarness` through trait objects defined in [`src/domain/interfaces.rs`](../../src/domain/interfaces.rs):

| Trait Port | Concrete Infrastructure Adapter | Purpose |
| :--- | :--- | :--- |
| `ILivingWorldEnv` | [`LivingWorldSandboxEnv`](../../src/infrastructure/living_world_env.rs) | 2.5D `elsword-client-core` town simulation, chat/whisper routing, seeded bonds & emergence reports |
| `IFlowRoleplayGateway` | [`FlowGatewayClient`](../../src/infrastructure/flow_gateway_client.rs) | Modal / local `HEAV3NS-FLOW` multi-model chat completions, vision, KV chaining & computer-use guard |
| `IPersonaSiloPool` | [`PersonaSiloPool`](../../src/infrastructure/persona_silo_pool.rs) | Hermetic per-character cognitive silos, `GLXB` v2 pools, `TITAN-FIREWALL`, Padded Room & Arbiter DR |
| `IWorldChronicleBlackboard` | [`WorldChronicleBlackboard`](../../src/infrastructure/world_chronicle_blackboard.rs) | Strictly-public shared town bulletin board with monotonic epochs |
| `INarrativePhaseStore` | [`FileNarrativePhaseStore`](../../src/infrastructure/phase_plan_store.rs) | Crash-persistent binary `.jsonb` storage for auto-rolling narrative phase plans |
| `IMicroSpatialSubstrate` | [`MicroSpatialAdapter`](../../src/infrastructure/micro_spatial_adapter.rs) | `HEAV3NS-MICRO` `VirtualDisplay`, CUA mediation & SHA-256 Rewind CAS |
| `IReplayLedger` | [`BinaryReplayLedger`](../../src/infrastructure/binary_replay_ledger.rs) | CRC32 `HPLR\x01` binary WAL with 4-case crash recovery & zero plain `.json` audit |
| `ITelemetrySink` | [`MicroTelemetrySink`](../../src/infrastructure/micro_telemetry_sink.rs) | `heav3ns-telemetry` RLVR emergence & reward scoring sink |

---

## 3. Tier-1 Modularity & Zero-Cycle Decomposition

To preserve `0` `SPI-203` Fat Module warnings (`<= 800` lines/file) and `0` `SPI-201` cycles across all 69 source modules:
- **Silo Engine Split:** [`persona_silo_pool.rs`](../../src/infrastructure/persona_silo_pool.rs) orchestrates the bounded LRU pool and delegates per-character silo internals to [`character_silo_state.rs`](../../src/infrastructure/character_silo_state.rs) and 8-shard archives to [`persona_context_pool.rs`](../../src/infrastructure/persona_context_pool.rs).
- **Flow Client Split:** [`flow_gateway_client.rs`](../../src/infrastructure/flow_gateway_client.rs) handles HTTP/Modal/KV transport while [`flow_offline_synthesizer.rs`](../../src/infrastructure/flow_offline_synthesizer.rs) owns tool schemas, first-person chemistry prompts, and character-voiced offline fallback synthesis.
- **World & Analytics Split:** [`living_world_env.rs`](../../src/infrastructure/living_world_env.rs) handles `elsword-client-core` 2.5D simulation and delegates bond seeding & emergence report assembly to [`living_world_analytics.rs`](../../src/infrastructure/living_world_analytics.rs).
- **Harness & HTTP Split:** [`harness_orchestrator.rs`](../../src/core/harness_orchestrator.rs) delegates multi-persona scene & CUA batch execution to [`harness_scene_runner.rs`](../../src/core/harness_scene_runner.rs); [`http_api.rs`](../../src/ui/http_api.rs) shares an acyclic leaf [`http_state.rs`](../../src/ui/http_state.rs) with [`http_silo_routes.rs`](../../src/ui/http_silo_routes.rs).
- **Persona Factory Acyclicity:** [`PersonaFactoryRegistry::with_builtin_heroes()`](../../src/personas/mod.rs) lives in `src/personas/mod.rs` so `factory.rs` never creates a cycle with `heroes/mod.rs`.

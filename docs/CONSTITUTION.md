<!-- [LAYER: UI] -->
# HEAV3NS-PLAYER Architectural Constitution

These non-negotiable architectural invariants govern every source module, bridge script, test, and document in **HEAV3NS-PLAYER**.

---

## 1. The 5-Zone Joyzoning Law

Every source file declares its exact zone on line 1 (`// [LAYER: <ZONE>]` for `.rs`, `<!-- [LAYER: UI] -->` for `.md`). Dependencies flow strictly downward, enforced by [`stability.config.json`](../stability.config.json), [`tests/joyzoning_and_invariants.rs`](../tests/joyzoning_and_invariants.rs), and `heav3ns-flow joy check`:

```mermaid
flowchart TD
  UI["UI (src/ui/, bridge/, docs/)"] --> CORE["CORE (src/core/ — 0% I/O)"]
  CORE --> DOMAIN["DOMAIN (src/domain/ — 0% I/O, I* Trait Ports)"]
  INFRA["INFRASTRUCTURE (src/infrastructure/ — Disk, WAL, HTTP, KNC, ClientSession)"] --> DOMAIN
  CORE --> PLUMBING["PLUMBING & PERSONAS (src/plumbing/, src/personas/ — 0% I/O)"]
  INFRA --> PLUMBING
  UI --> DOMAIN
  UI --> PLUMBING
```

| Zone | Allowed Responsibilities | Forbidden |
| :--- | :--- | :--- |
| **`PLUMBING`** (`src/plumbing/`, `src/personas/`) | Pure emergence math, Conversational Gravity, hysteresis folding, pyramid prompt stitching, CRC32/WAL codecs, 15-world Elrios atlas, 8 hero factories & `PairwiseBondSeed` blueprints | Importing `DOMAIN`, `INFRASTRUCTURE`, `CORE`, or `UI`; any disk, network, or process I/O |
| **`DOMAIN`** (`src/domain/`) | Pure entities, observations, emergence reports, silo/chronicle/phase types, error enums, and `I*` trait ports | Any `std::fs`, `reqwest`, `tokio::net`, or upward imports |
| **`INFRASTRUCTURE`** (`src/infrastructure/`) | Concrete implementations of `I*` traits (`LivingWorldSandboxEnv`, `FlowGatewayClient`, `PersonaSiloPool`, `PersonaContextPool`, `WorldChronicleBlackboard`, `SiloDrVault`, `BinaryReplayLedger`, `KncProtocolDriver`) | Circular imports (`SPI-201`); bypassing `DOMAIN` contracts |
| **`CORE`** (`src/core/`) | Pure orchestration (`PlayerHarness`, `SocialReflexController`, `NarrativePhaseEngine`, `RoleplayStrategyPlanner`, `SocialLegion`, `PencilPreview`, `CuaSettlement`, `FlightSuite`) | Direct `std::fs` or direct `reqwest` I/O |
| **`UI`** (`src/ui/`, `bridge/`, `docs/`) | CLI dispatch, 34-route Axum HTTP control plane, 17-tool Native MCP server, Stdio JSONL worker, Node CDP browser bridge, and Diátaxis documentation | Bypassing `PlayerHarness` to mutate silo or WAL state directly |

---

## 2. The RP-Room-Slot-Only & Zero-Combat Peaceful Inhabitation Law

`HEAV3NS-PLAYER` is exclusively a **peaceful Roleplay, Persona Inhabitation, Unique Chat & Emergent Behavior Observatory**, and defaults to **`ZoneContainmentPolicy::RpRoomSlotOnly`** for initial tests:
1. **RP-Room-Slot-Only Containment ([`rp_room_policy.rs`](../src/plumbing/rp_room_policy.rs)):** Harnesses may occupy **only** the 4 RP Room Cast Slots (`0..=3`) inside `mode == "roleplay_room"` Story Rooms. Towns (`/v1/presence/*`, `btn-world-map`, town walking, `travel_to_world`), sparring combat stages (`data-spar-launch`, `free_training`, `team_match`, `team_death_match`, `survival`), PvP arenas (`/v1/pvp/*`), and dungeons (`/api/dungeon/*`) are structurally blocked across reflex, Spatial UI, server client, and browser bridge layers.
2. **Physics & Reflex Hard Strip:** `attack_z`, `attack_x`, `skill_slot`, and `awake` are unconditionally forced to `false`/`0` in both [`SocialReflexController`](../src/core/social_reflex.rs) and [`LivingWorldSandboxEnv::step_persona`](../src/infrastructure/living_world_env.rs).
3. **Browser Bridge Hard Strip:** [`bridge/heav3ns-player-bridge.mjs`](../bridge/heav3ns-player-bridge.mjs) defaults to `rpRoomOnly = true` (zero town walking, zero `travelToWorld`, zero sparring launches) and never dispatches combat keycodes (`KeyZ`, `KeyX`, `KeyA`, `KeyS`, `KeyD`, `KeyC`, `ControlLeft`).
4. **0ms Human Override:** Any human key press, `#inp-chat` interaction, or `POST /v1/player/override` latch immediately yields agent movement and chat dispatch on the very next `60 Hz` tick.

---

## 3. Hermetic Per-Character Epistemic Isolation Law

Every inhabiting persona owns an isolated cognitive silo inside [`PersonaSiloPool`](../src/infrastructure/persona_silo_pool.rs):
1. **Zero Cross-Persona Telepathy:** Private whispers (`ChatChannelKind::PrivateWhisper`) enter **only** sender and recipient silos; `InnerMonologue` never leaves its owner silo; `WorldChronicleBlackboard` rejects whispers and secret agendas.
2. **Cryptographic Stream Integrity:** All four per-character lanes (`PublicWitnessed`, `PrivateWhisper`, `InnerMonologue`, `EpisodicVault`) maintain independent SHA-256 hash chains verified by `verify_all_silos()`, paired with an FNV-1a `SoulProfile` integrity seal.
3. **Zero-Trust Memory Hygiene:** Every overheard utterance passes through `TITAN-FIREWALL` Stage-1 prompt-injection/Trojan-Unicode scanning and `DeterministicSecretRedactor` before entering memory, escalating repeat violations along the 5-tier `PaddedRoomManager` ladder (`Nominal → Monitored → Restricted → Quarantined → Frozen`).

---

## 4. Binary-Only Sovereign Storage Law (Zero Plain `.json` on Disk)

Runtime data directories (`.heav3ns-player-data/**`) must **never** contain plain `.json` files:
- **`HPLR\x01` Binary WAL** — CRC32-authenticated append-only replay & emergence frames with 4-case crash recovery ([`binary_wal_codec.rs`](../src/plumbing/binary_wal_codec.rs)).
- **`GLXB` v2 Sharded Context Pools** — 8 deterministic FNV-1a zlib-compressed `.jsonb` shards + `manifest.jsonb` per character with SHA-256 verification ([`persona_context_pool.rs`](../src/infrastructure/persona_context_pool.rs)).
- **Binary `.jsonb` State & Arbiter DR** — Silo checkpoints, `WorldChronicleBlackboard`, `FileNarrativePhaseStore`, and `SiloDrVault` snapshots persist strictly as binary `.jsonb`, audited automatically by `heav3ns-player audit`.
- **Atomic `RWND` Rewind Bundles** — Time-machine checkpoints hash both world state and all character silos together to make "future memory bleed" structurally impossible.

---

## 5. Safety, Modularity, Wire Fidelity & Documentation Sovereignty

- **Memory & Panic Safety:** `#![forbid(unsafe_code)]` at [`src/lib.rs`](../src/lib.rs) and [`src/main.rs`](../src/main.rs); **`0` `.unwrap()` / `.expect()`** anywhere in `src/` (enforced by [`tests/joyzoning_and_invariants.rs`](../tests/joyzoning_and_invariants.rs)).
- **Tier-1 Modularity:** Every `.rs` module stays **`<= 800` lines** (`0 SPI-203` Fat Modules) with `0` cycles (`SPI-201`) and `100.0%` Repo Rot Index (`SPOTLESS`).
- **`HEAV3NS-FLOW` Wire Fidelity:** Always send `kv_write_policy: "default" | "gpu_only" | "no_store"`, keep `continuation_id` strictly ASCII `[A-Za-z0-9_-]` (no colons), and communicate over HTTP/SSE (never path-link `heav3ns-flow` in `Cargo.toml`).
- **Documentation Sovereignty:** Every `.md` file carries `<!-- [LAYER: UI] -->` on line 1, resolves `0` broken links under `heav3ns-flow joy docs-check .`, and stays synchronized via [`CODE_TO_DOC_MAP.md`](CODE_TO_DOC_MAP.md).

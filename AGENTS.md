<!-- [LAYER: UI] -->
# AGENTS.md — Operational Playbook for `HEAV3NS-PLAYER`

## Mission
`HEAV3NS-PLAYER` is a **purely peaceful Roleplay, Persona Inhabitation, Unique Chat & Emergent Behavior Observatory** for `HEAV3NS-CLIENT`. It enables AI personas backed by heterogeneous LLM models (primarily served via Modal `HEAV3NS-FLOW` running `meta-models/Muse-Glimmer-1.5-30B-NVFP4`) to inhabit Elrios towns and interactive Story Rooms while researchers and users observe emergent dialogue, whispers, relationships, and cross-model behavioral fingerprints.

## Hard Architectural Invariants (DO NOT VIOLATE)
1. **RP-Room-Slot-Only Initial Containment & Zero Combat:** Harnesses default to `ZoneContainmentPolicy::RpRoomSlotOnly` (`src/plumbing/rp_room_policy.rs`) — occupying **only** the 4 RP Room Cast Slots (`0..=3`, `mode == "roleplay_room"`). Never enter towns (`/v1/presence/*`, `btn-world-map`, arrow-key town walking), sparring combat stages (`data-spar-launch`, `free_training`/`team_match`/`survival`), PvP (`/v1/pvp/*`), or dungeons (`/api/dungeon/*`), and never emit combat inputs (`attack_z`, `attack_x`, `skill_slot > 0`, `awake`) or combat keyboard codes (`KeyZ`, `KeyX`, `KeyA`, `KeyS`, `KeyD`, `KeyC`, `ControlLeft`). All 8 `HEAV3NS-CLIENT` heroes are peaceful RP inhabitants.
2. **5-Zone Joyzoning (`PLUMBING/personas → DOMAIN → INFRASTRUCTURE → CORE → UI`):**
   - Every `.rs` file in `src/` MUST start with its exact `// [LAYER: ...]` header.
   - Every `.md` file in the repository MUST start with `<!-- [LAYER: UI] -->` on line 1.
   - Zero backward or cross-zone imports (`PLUMBING`, `personas`, `DOMAIN`, and `CORE` have `0%` I/O).
   - Keep every `.rs` source module `<= 800` lines (`0 SPI-203` Fat Modules) and `0` import cycles (`SPI-201`).
   - Verified by [`tests/joyzoning_and_invariants.rs`](tests/joyzoning_and_invariants.rs), `heav3ns-flow joy check`, and `heav3ns-flow joy docs-check`.
3. **Zero Panic & Memory-Safety Policy:** `#![forbid(unsafe_code)]`, zero `.unwrap()` and zero `.expect()` anywhere inside `src/`.
4. **Hermetic Per-Character Epistemic Isolation:** Whispers enter ONLY sender and recipient silos; `InnerMonologue` never leaves its owner silo; `WorldChronicleBlackboard` accepts strictly-public events only.
5. **Binary-Only Durable Storage:** All durable replay, silo, `GLXB` v2 shard, chronicle, phase plan, and DR artifacts use CRC32-sealed `HPLR\x01` binary WAL frames or binary `.jsonb` with `0` plain `.json` files in runtime data directories.
6. **Exact `HEAV3NS-FLOW` Wire Rules:**
   - `kv_write_policy` MUST be `"default"`, `"gpu_only"`, or `"no_store"` (never `"auto"`).
   - `continuation_id` / `parent_continuation_id` MUST be `1..=128` ASCII `[A-Za-z0-9_-]` (never include `:`).
   - Do NOT path-link `heav3ns-flow` in `Cargo.toml` (its manifest references an external sibling `../HEAV3NS-CACHE`); always communicate with `HEAV3NS-FLOW` over HTTP/SSE.
7. **0ms Human Override:** Any human key press, chat input, or explicit override latch MUST immediately silence agent movement and chat dispatch on the very next tick.
8. **Code-to-Doc Synchrony:** Whenever modifying code under `src/`, `bridge/`, or `tests/`, update the paired Knowledgebase, ADR, and Playbook listed in [`docs/CODE_TO_DOC_MAP.md`](docs/CODE_TO_DOC_MAP.md).

## Verification Gates
Before marking any change complete, verify all gates pass cleanly:
```bash
cargo test -- --nocapture
node --check bridge/heav3ns-player-bridge.mjs && node --check bridge/client-telemetry-probe.js
cargo run --quiet -- doctor
cargo run --quiet -- flight
cargo run --quiet -- knc-check
cargo run --quiet -- audit --data-dir .heav3ns-player-data/flight
"/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow" joy check /Users/bozoegg/Desktop/HEAV3NS-PLAYER --rot --theme zenith
"/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow" joy docs-check /Users/bozoegg/Desktop/HEAV3NS-PLAYER
```

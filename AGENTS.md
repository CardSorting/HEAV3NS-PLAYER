# AGENTS.md — Operational Playbook for `HEAV3NS-PLAYER`

## Mission
`HEAV3NS-PLAYER` is a **purely peaceful Roleplay, Persona Inhabitation, Unique Chat & Emergent Behavior Observatory** for `HEAV3NS-CLIENT`. It enables AI personas backed by heterogeneous LLM models (primarily served via Modal `HEAV3NS-FLOW` running `meta-models/Muse-Glimmer-1.5-30B-NVFP4`) to inhabit Elrios towns and interactive Story Rooms while researchers and users observe emergent dialogue, whispers, relationships, and cross-model behavioral fingerprints.

## Hard Architectural Invariants (DO NOT VIOLATE)
1. **Zero PvP & Zero Dungeon Combat:** Never emit combat inputs (`attack_z`, `attack_x`, `skill_slot > 0`, `awake`) or combat keyboard codes (`KeyZ`, `KeyX`, `KeyA`, `KeyS`, `KeyD`, `KeyC`, `ControlLeft`). All 8 `HEAV3NS-CLIENT` heroes are full, peaceful world inhabitants.
2. **5-Zone Joyzoning (`PLUMBING → DOMAIN → INFRASTRUCTURE → CORE → UI`):**
   - Every `.rs` file in `src/` MUST start with its exact `// [LAYER: ...]` header.
   - Zero backward or cross-zone imports (`PLUMBING` and `DOMAIN` have 0% I/O; `CORE` depends only on `DOMAIN` and `PLUMBING`).
   - Verified by `tests/joyzoning_and_invariants.rs` and `heav3ns-flow joy check`.
3. **Zero Panic Policy:** `#![forbid(unsafe_code)]`, zero `.unwrap()` and zero `.expect()` anywhere inside `src/`.
4. **Binary-Only Durable Storage:** All durable replay/emergence logs use CRC32-sealed `HPLR\x01` binary WAL frames with 4-case crash recovery and `0` plain `.json` files in runtime data directories.
5. **Exact `HEAV3NS-FLOW` Wire Rules:**
   - `kv_write_policy` MUST be `"default"`, `"gpu_only"`, or `"no_store"` (never `"auto"`).
   - `continuation_id` / `parent_continuation_id` MUST be `1..=128` ASCII `[A-Za-z0-9_-]` (never include `:`).
   - Do NOT path-link `heav3ns-flow` in `Cargo.toml` (its manifest points to an absent sibling `../HEAV3NS-CACHE`); always communicate with `HEAV3NS-FLOW` over HTTP/SSE.
6. **0ms Human Override:** Any human key press, chat input, or explicit override latch MUST immediately silence agent movement and chat dispatch on the very next tick.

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
```

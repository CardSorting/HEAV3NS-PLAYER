<!-- [LAYER: UI] -->
# PB-007: Joyzoning, `docs-check`, Flight Suite & Preflight Doctor Triage

## Trigger Conditions
- `heav3ns-flow joy check . --rot --theme zenith` reports a layer violation, `SPI-201` circular import, `SPI-203` Fat Module (`> 800` lines), or Repo Rot finding.
- `heav3ns-flow joy docs-check .` reports a missing `<!-- [LAYER: UI] -->` header or broken relative link.
- `cargo test --test joyzoning_and_invariants`, `heav3ns-player doctor`, or `heav3ns-player flight` fails.

## Diagnosis
Run the full diagnostic suite to pinpoint the exact failing gate:
```bash
cargo test -- --nocapture
cargo run --quiet -- doctor
cargo run --quiet -- flight
"/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow" joy check /Users/bozoegg/Desktop/HEAV3NS-PLAYER --rot --theme zenith
"/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow" joy docs-check /Users/bozoegg/Desktop/HEAV3NS-PLAYER
```

## Recovery Procedure
1. **Missing Layer Header (`// [LAYER: ...]` or `<!-- [LAYER: UI] -->`):**
   - Add the exact layer comment on line 1 matching [`stability.config.json`](../../stability.config.json).
2. **`SPI-201` Circular Dependency:**
   - Extract shared state or types into an acyclic leaf module (pattern: [`src/ui/http_state.rs`](../../src/ui/http_state.rs) breaking `http_api.rs` ↔ `http_silo_routes.rs`, or placing `with_builtin_heroes()` in [`src/personas/mod.rs`](../../src/personas/mod.rs)).
3. **`SPI-203` Fat Module Warning (`> 800` lines):**
   - Split cohesive helper logic into a companion module in the same zone (pattern: `living_world_env.rs` + `living_world_analytics.rs`, `flow_gateway_client.rs` + `flow_offline_synthesizer.rs`, `persona_silo_pool.rs` + `character_silo_state.rs`).
4. **`.unwrap()` / `.expect()` Found in `src/`:**
   - Replace with `?`, `.unwrap_or(...)`, `.unwrap_or_else(...)`, or explicit `PlayerError` mapping (note: tests under `tests/` may use `.expect(...)`, never `src/`).
5. **Broken Markdown Link in `docs-check`:**
   - Fix the relative path from the document's directory and verify with `heav3ns-flow joy docs-check .`.
6. **Doctor `PD-04` or `PD-06` Failure:**
   - For `PD-04` (WAL/Zero-JSON), check [PB-003](PB-003-wal-corruption-glxb-shard-recovery-and-arbiter-silo-dr.md). For `PD-06` (KNC wire), verify `elsword-client-core` path in [`Cargo.toml`](../../Cargo.toml) and run `cargo run --quiet -- knc-check`.

## Verification
- `cargo test` passes `22/22` with `0` warnings.
- `heav3ns-flow joy check . --rot --theme zenith` reports `Status: SOVEREIGN`, `Rot Index: 100.0% (SPOTLESS)`, `0` violations, `0` `SPI-203`.
- `heav3ns-flow joy docs-check .` exits `0` with `0` issues across all `.md` files.

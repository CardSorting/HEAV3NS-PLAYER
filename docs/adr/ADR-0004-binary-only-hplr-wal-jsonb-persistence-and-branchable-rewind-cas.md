<!-- [LAYER: UI] -->
# ADR-0004: Zero Plain `.json` Storage, `HPLR\x01` CRC32 WAL, `.jsonb` Persistence & Atomic `RWND` World+Silo Rewind CAS

- **Status**: Accepted (Phases P3, P5)
- **Origin Strategies**: `HEAV3NS-FLOW ADR-0002`, `HEAV3NS-MICRO` Rewind CAS

## Context

Plain `.json` runtime files tear silently on power loss, inflate disk usage, and make partial corruption undetectable. Furthermore, rewinding only 2.5D world positions without rewinding character cognitive silos leaves characters remembering abandoned future timelines ("future memory bleed").

## Decision

1. **Zero Plain `.json` Runtime Storage Law:** Ban plain `.json` files anywhere inside runtime data directories. Persist replay events as IEEE CRC32-framed `HPLR\x01` binary WAL records ([`binary_wal_codec.rs`](../../src/plumbing/binary_wal_codec.rs)) and all state/silo/shard/chronicle/phase/DR artifacts as binary `.jsonb`.
2. **Strict 4-Case WAL Crash Recovery:** Clean replay, automatic truncation of torn EOF tails, fail-closed rejection of middle-file corruption, and fail-closed rejection of sequence discontinuity/duplicates.
3. **Atomic `RWND` World+Silo Rewind Bundle:** [`PlayerHarness::save_rewind_checkpoint`](../../src/core/harness_orchestrator.rs) prefixes `b"RWND"` + `env_len` + world snapshot + `PersonaSiloPool` snapshot into one SHA-256 CAS entry in `MicroSpatialAdapter`; `restore_rewind_checkpoint` restores both atomically.

## Consequences

- **Positive:** Crash-safe durable replay, zero plain `.json` drift, and clean "what-if" multi-branch emergence experiments with zero future memory bleed.
- **Trade-off:** Operators inspect stored state via `heav3ns-player` CLI, HTTP APIs, or MCP tools rather than opening raw `.json` files in a text editor.

## Verification

- `cargo test --test integration_harness test_binary_wal_four_case_crash_recovery_and_zero_json_audit`
- `cargo test --test silo_and_memory test_time_machine_rewind_eliminates_future_memory_bleed_and_http_silo_endpoints`
- `cargo run --quiet -- audit --data-dir .heav3ns-player-data/phases-cli` (`plain_json_files=0`, `clean=true`)

<!-- [LAYER: UI] -->
# ADR-0008: Auto-Rolling Narrative Phases (`G51`–`G58`), Strictly-Public `WorldChronicleBlackboard` & Arbiter `SiloDrVault`

- **Status**: Accepted (Phase P5)
- **Origin Strategies**: `HEAV3NS-MICRO` Auto-Rolling Phases (`G51`–`G58`), Delta Blackboard (`G15`–`G18`), Arbiter DR (`ADR-0022`)

## Context

Long-running multi-persona roleplay arcs risk stalling indefinitely in repetitive opening banter, leaking private secrets when sharing town-wide lore, or losing accumulated character memory if an on-disk silo becomes corrupted during a host crash.

## Decision

1. **Crash-Persistent Auto-Rolling `NarrativePhaseEngine`:** Orchestrate structured 4-phase story arcs (`phase-1..phase-4`) in [`narrative_phase_engine.rs`](../../src/core/narrative_phase_engine.rs) backed by binary `.jsonb` persistence ([`phase_plan_store.rs`](../../src/infrastructure/phase_plan_store.rs)), real context-token budget accounting, milestone owner/evidence attribution, bounded remediation passes, and automatic `LUMI-CONTEXT/1` checkpoint pinning across every participant's `GLXB` v2 shard pool on phase exit.
2. **Strictly-Public `WorldChronicleBlackboard`:** Provide a shared town bulletin board ([`world_chronicle_blackboard.rs`](../../src/infrastructure/world_chronicle_blackboard.rs)) with monotonic epochs (`last_chronicle_epoch` deltas per silo) that rejects any whisper, secret, or private monologue at write time.
3. **Arbiter `SiloDrVault`:** Persist SHA-256 verified full-silo `.jsonb` disaster recovery backups ([`silo_dr_vault.rs`](../../src/infrastructure/silo_dr_vault.rs)) supporting `snapshot`, `scrub`, and `recover` across CLI, HTTP (`/v1/player/silos/dr/*`), and MCP (`silo_disaster_recovery`).

## Consequences

- **Positive:** Stories progress organically through rich dramatic beats with verifiable milestone evidence, shared world lore stays leak-free, and character memory survives host failures cleanly.
- **Trade-off:** Operators should run periodic DR scrubs (`POST /v1/player/silos/dr/scrub`) and `GLXB` pool sweeps on very long-lived servers.

## Verification

- `cargo test --test silo_and_memory test_chronicle_deltas_per_silo_loop_breaker_arena_dr_recovery_and_persistent_phases`
- `cargo run --quiet -- phases --story tpl_velder_shadows --rounds 6`

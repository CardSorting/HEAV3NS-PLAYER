<!-- [LAYER: UI] -->
# ADR-0001: 5-Zone Joyzoning, DIP `I*` Ports & Hard Zero-Combat Peaceful Inhabitation

- **Status**: Accepted (Phases P1, P3, P5)
- **Origin Strategies**: `HEAV3NS-MICRO ADR-0001`, `HEAV3NS-FLOW ADR-0001`

## Context

An early general-purpose game-player harness mixes PvP/dungeon combat routines, direct disk/HTTP I/O inside orchestration loops, and tightly coupled monolithic files — undermining both architectural cleanliness and the core mission of observing peaceful, emergent multi-model social roleplay.

## Decision

1. **Strict 5-Zone Joyzoning (`PLUMBING/personas → DOMAIN → INFRASTRUCTURE → CORE → UI`):** Every `.rs` file declares `// [LAYER: <ZONE>]` on line 1; `PLUMBING`, `personas`, `DOMAIN`, and `CORE` perform `0%` I/O; concrete adapters implement `I*` traits in [`src/domain/interfaces.rs`](../../src/domain/interfaces.rs) and are wired strictly in [`src/lib.rs`](../../src/lib.rs).
2. **Tier-1 Modularity & Memory Safety:** Enforce `#![forbid(unsafe_code)]`, `0` `.unwrap()`/`.expect()` in `src/`, `0` `SPI-201` cycles, and `<= 800` lines per `.rs` file (`0 SPI-203`).
3. **Hard Zero-Combat Peaceful Boundary:** Strip all PvP and dungeon logic permanently; force `attack_z=false`, `attack_x=false`, `skill_slot=0`, `awake=false` at both [`SocialReflexController`](../../src/core/social_reflex.rs) and [`LivingWorldSandboxEnv`](../../src/infrastructure/living_world_env.rs), and omit all combat keycodes from [`bridge/heav3ns-player-bridge.mjs`](../../bridge/heav3ns-player-bridge.mjs).

## Consequences

- **Positive:** All `CORE` orchestration, reflex, phase, and legion logic is deterministic and fast to test without sockets or disk; peaceful town roleplay can never accidentally trigger combat.
- **Trade-off:** Introducing new infrastructure adapters requires defining a clean `DOMAIN` port first and composing it in `src/lib.rs`.

## Verification

- `cargo test --test joyzoning_and_invariants` (`2/2 PASS`)
- `cargo run --quiet -- flight` (`RP-02` zero-combat across all 8 heroes)
- `heav3ns-flow joy check . --rot --theme zenith` (`Status: SOVEREIGN`, `0` violations, `0` `SPI-203`)

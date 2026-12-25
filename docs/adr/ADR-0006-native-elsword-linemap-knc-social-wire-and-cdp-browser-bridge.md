<!-- [LAYER: UI] -->
# ADR-0006: Native `elsword-client-core` 2.5D LineMap Physics, Authentic KNC Social Wire & Zero-Dependency CDP Bridge

- **Status**: Accepted (Phases P1, P3)
- **Origin Strategies**: `HEAV3NS-CLIENT` Native Parity

## Context

Simulating characters with abstract coordinates disconnected from `HEAV3NS-CLIENT` drifts away from actual Elrios town rails, portal bounds, and KNC/UDP wire framing, while bloated headless-browser dependencies make live WebGL2 inhabitation fragile to install and operate.

## Decision

1. **Direct `elsword-client-core` Linking:** Link `elsword-client-core` directly in [`Cargo.toml`](../../Cargo.toml) so [`LivingWorldSandboxEnv`](../../src/infrastructure/living_world_env.rs) steps every persona on genuine 2.5D LineMap segments via `ClientSession::step_player` (with combat fields stripped).
2. **Authentic KNC Social Wire Driver:** Implement [`KncProtocolDriver`](../../src/infrastructure/knc_protocol_driver.rs) verifying `EVENT_ACCEPT_CONNECTION_NOT` SA handshake, `EnterVillage`, Public Chat, Whisper Chat, and UDP town pose loopback (`heav3ns-player knc-check` & Doctor `PD-06`).
3. **15-World Atlas & Catalog Parity:** Mirror `ELRIOS_WORLD_CHAIN` (Ruben → Velder Airship → Hamel) in [`world_atlas.rs`](../../src/plumbing/world_atlas.rs) and all 8 Story Templates, 5 Room Moods, and d20 Fate Dice in [`roleplay_catalog.rs`](../../src/plumbing/roleplay_catalog.rs).
4. **Zero-Dependency Node CDP Bridge (`bridge/`):** Connect live `HEAV3NS-CLIENT` browser tabs (`http://127.0.0.1:5178`) via built-in Node 20 `fetch` + `WebSocket` (`bridge/heav3ns-player-bridge.mjs` + `bridge/client-telemetry-probe.js`) with zero `npm` packages and zero combat keycodes.

## Consequences

- **Positive:** Identical 2.5D movement physics and KNC social framing between headless simulation and live browser inhabitation, with zero Node dependency bloat.
- **Trade-off:** Requires Chrome/Chromium launched with `--remote-debugging-port=9222` when attaching to a live browser session.

## Verification

- `cargo run --quiet -- knc-check` & `cargo run --quiet -- doctor` (`PD-01`, `PD-06`)
- `node --check bridge/heav3ns-player-bridge.mjs && node --check bridge/client-telemetry-probe.js`

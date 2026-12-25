<!-- [LAYER: UI] -->
# PB-004: Live CDP Browser Bridge, Human Override & CUA Settlement Triage

## Trigger Conditions
- `bridge/heav3ns-player-bridge.mjs` exits with `No matching HEAV3NS-CLIENT page found on CDP port 9222`.
- Agent stops moving or speaking in the live `HEAV3NS-CLIENT` tab (`reflex_reason: "human_override_yield"` or `"posture_observe_or_draft"`).
- `POST /v1/player/spatial-ui/batch` halts early with `CUA_BATCH_STALE_SOM_HALT`.

## Diagnosis
1. Verify CDP endpoint, control-plane liveness, and current harness posture/override latch:
   ```bash
   curl -s http://127.0.0.1:9222/json/list | head -n 30
   curl -s http://127.0.0.1:8095/healthz
   curl -s http://127.0.0.1:8095/v1/player/state
   ```
2. Verify bridge JS syntax:
   ```bash
   node --check bridge/heav3ns-player-bridge.mjs && node --check bridge/client-telemetry-probe.js
   ```

## Recovery Procedure
1. **No Matching CDP Target (`5178`):**
   - Ensure `HEAV3NS-CLIENT` web dev server is open in a Chrome/Chromium instance launched with `--remote-debugging-port=9222`, or pass `--target-match <url-substring>` if running on a custom port.
   - Run with `--dry-run` first to inspect live observations before dispatching inputs.
2. **Agent Frozen on Human Override (`human_override_latched: true`):**
   - This is expected safety behavior whenever you press a key or click `#inp-chat`. When ready to resume autonomous roleplay, clear the latch and confirm posture is `roleplay_active` (or `world_autonomous`):
     ```bash
     curl -s -X POST http://127.0.0.1:8095/v1/player/override -H 'Content-Type: application/json' -d '{"active":false}'
     curl -s -X POST http://127.0.0.1:8095/v1/player/posture -H 'Content-Type: application/json' -d '{"posture":"roleplay_active"}'
     ```
3. **`CUA_BATCH_STALE_SOM_HALT` in Multi-Step Spatial UI Batch:**
   - A modal or world transition invalidated prior `som_id` bounding boxes. Never re-run stale numeric `som_id`s; either target semantic `target_id`s (e.g. `"btn-roleplay-room"`, `"btn-poses"`, `"inp-chat"`) or re-capture a fresh `WorldObservation` before issuing the next batch step.

## Verification
- `GET /v1/player/state` shows `human_override_latched: false` and desired `posture`.
- `cargo run --quiet -- flight` passes `RP-03` (Human Override) and `RP-08` (CUA Settlement).

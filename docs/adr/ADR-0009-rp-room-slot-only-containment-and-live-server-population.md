<!-- [LAYER: UI] -->
# ADR-0009: RP-Room-Slot-Only Containment & Live 4-Slot `HEAV3NS-SERVER` RP Room Population

- **Status**: Accepted (Phase P8)
- **Origin Strategies**: Initial-Test Roleplay Containment, Cross-Repo `HEAV3NS-SERVER` + `HEAV3NS-CLIENT` RP Slot Parity

## Context

For initial multi-model roleplay tests against live [`HEAV3NS-SERVER`](file:///Users/bozoegg/Downloads/HEAV3NS-GAME/HEAV3NS-SERVER-main) and [`HEAV3NS-CLIENT`](file:///Users/bozoegg/Downloads/HEAV3NS-GAME/HEAV3NS-CLIENT-main), AI persona harnesses must NOT wander public towns (`/v1/presence/heartbeat`, `EnterVillage`, `btn-world-map`), enter sparring combat stages (`data-spar-launch`, `free_training`, `team_match`, `team_death_match`, `survival`), queue for PvP (`/v1/pvp/arena/*`), or enter dungeons (`/api/dungeon/queue*`). Instead, harnesses must cleanly populate only the **4 RP Room Cast Slots (`0..=3`)** displayed inside `HEAV3NS-CLIENT`'s Story Rooms panel (`SparringRoomState`).

## Decision

1. **Default `ZoneContainmentPolicy::RpRoomSlotOnly` ([`rp_room_policy.rs`](../../src/plumbing/rp_room_policy.rs)):**
   - `PlayerHarness` defaults to `ZoneContainmentPolicy::RpRoomSlotOnly`.
   - [`SocialReflexController::decide_in_zone`](../../src/core/social_reflex.rs) zeroes all town locomotion (`move_x=0`, `jump=false`, `sprint=false`), strips `travel_world_slug`, converts `PortalTravel`/`WanderExplore` into seated banter (`reflex_reason = "rp_room_slot_seated"`), while keeping full in-room chat, emotes, whispers, poses, d20 dice, story choices, and mood shifts active.
   - `validate_spatial_ui_target` blocks clicking `btn-world-map`, `portal`, `data-spar-launch` ("Enter 3D Scene"), `sparring_stage`, `free_training`, `pvp`, `arena`, and `dungeon`.
   - `validate_server_rp_endpoint` enforces an HTTP allowlist on `HEAV3NS-SERVER` calls allowing ONLY `/v1/auth/*`, `/v1/login/register`, `/v1/sparring/rooms*`, and `/v1/events/stream?topic=sparring:*` — structurally blocking `/v1/presence*`, `/v1/chat*`, `/v1/pvp/*`, and `/api/dungeon/*`.
2. **Server-Side & Client-Side 4-Slot RP Room Parity:**
   - `HEAV3NS-SERVER` enforces `mode == "roleplay_room"` and slots `0..=3` whenever `rp_room_only || is_ai_harness` is set (returning HTTP `403 Forbidden` against combat sparring rooms), tags `is_ai_harness` + `model_id` on `SparringSlotRecord`, and exposes `GET /v1/sparring/rooms/:room_id` and `POST /v1/sparring/rooms/:room_id/leave`.
   - `HEAV3NS-CLIENT` syncs live server `roleplay_room` entries and their 4 occupied cast slots + chronicles directly into `SparringRoomState` via `syncOnlineRpRooms(...)`.
3. **Live Populator (`HeavensServerRpRoomClient` + `heav3ns-player populate-room`) & Locked CDP Bridge:**
   - [`server_rp_room_client.rs`](../../src/infrastructure/server_rp_room_client.rs) registers/authenticates dedicated harness accounts per persona, creates/joins a 4-slot `roleplay_room` (`RP_ROOM_MAX_SLOTS = 4`), posts non-whisper in-character chronicles, and vacates slots cleanly.
   - [`bridge/heav3ns-player-bridge.mjs`](../../bridge/heav3ns-player-bridge.mjs) & [`bridge/client-telemetry-probe.js`](../../bridge/client-telemetry-probe.js) default to `rpRoomOnly = true`, suppressing all arrow-key town walking and `travelToWorld`.

## Consequences

- **Positive:** Harnesses cannot accidentally enter towns, launch combat sparring stages, or touch PvP/dungeon queues during initial live tests, while up to 4 heterogeneous-model personas visibly populate Story Room cast slots `0..=3` in `HEAV3NS-CLIENT`.
- **Trade-off:** Full town-walking observatory experiments require explicitly opting into `ZoneContainmentPolicy::PeacefulTownObservatory` (or `--allow-town-walk` on the CDP bridge).

## Verification

- `cargo test --test roleplay_emergence test_rp_room_slot_only_policy_blocks_towns_sparring_pvp_and_dungeons`
- `cargo test --test roleplay_emergence test_live_server_rp_room_population_enforces_four_slots_and_blocks_sparring_rooms`
- `heav3ns-player populate-room --server-url http://127.0.0.1:8080 --story tpl_velder_shadows --cohort velder_mystery_salon --transcript`

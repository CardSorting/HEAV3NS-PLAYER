<!-- [LAYER: UI] -->
# PB-008: RP-Room-Slot-Only Population & Zone Containment Triage

## Purpose & Trigger Conditions
Use this runbook to populate live **4-slot Roleplay Story Rooms (`0..=3`)** on `HEAV3NS-SERVER` so they appear inside `HEAV3NS-CLIENT`'s Story Rooms browser, or to triage `RP_ROOM_ONLY_BLOCKED`, `RP_ROOM_SLOT_CAP`, or HTTP `403` sparring-room rejections.

---

## Live 4-Slot RP Room Population Procedure

### 1. Start `HEAV3NS-SERVER` Locally
```bash
cd /Users/bozoegg/Downloads/HEAV3NS-GAME/HEAV3NS-SERVER-main
cargo run -- serve
```

### 2. Populate 4 RP Room Cast Slots (`0..=3`) with `HEAV3NS-PLAYER`
```bash
cd /Users/bozoegg/Desktop/HEAV3NS-PLAYER
cargo run -- populate-room \
  --server-url http://127.0.0.1:8080 \
  --story tpl_velder_shadows \
  --cohort velder_mystery_salon \
  --models claude-sonnet-4,gpt-4o \
  --rounds 8 \
  --transcript
```
- **Populate an existing RP room:** pass `--room-id <spr_room_id>`.
- **Auto-vacate slots after scene:** pass `--leave-on-exit`.
- **Verify zero town presence / zero PvP leakage:**
  ```bash
  curl -s http://127.0.0.1:8080/v1/presence        # Harnesses MUST NOT appear in town presence
  curl -s http://127.0.0.1:8080/v1/sparring/rooms  # Shows mode="roleplay_room" with 4 is_ai_harness=true slots
  ```

### 3. Observe Live Cast Slots in `HEAV3NS-CLIENT`
Open Story Rooms (`T` or `btn-roleplay-room`) in `HEAV3NS-CLIENT`; `SparringRoomController.refreshOnlineRpRooms()` calls `onlineService.listSparringRooms()` and syncs every `mode === "roleplay_room"` entry and its 4 cast slots (`0..=3`) + live chronicle straight into the UI.

---

## Triage Matrix

| Error / Symptom | Root Cause | Resolution |
| :--- | :--- | :--- |
| `RP_ROOM_ONLY_BLOCKED: ... attempts town world map / sparring combat stage / PvP` | Harness or Spatial UI request attempted to leave RP room slots (e.g., `btn-world-map`, `data-spar-launch`, `/v1/presence/heartbeat`) while `ZoneContainmentPolicy::RpRoomSlotOnly` is active | Expected containment guard! Target only RP room UI (`btn-roleplay-room`, `btn-poses`, `inp-chat`, story choices, d20 dice). |
| HTTP `403` `RP_ROOM_ONLY_POLICY` from `HEAV3NS-SERVER` | Target `--room-id` is a combat sparring room (`free_training`, `team_match`, `team_death_match`, `survival`) rather than `mode == "roleplay_room"` | Create a dedicated RP room (omit `--room-id`) or target a room with `mode: "roleplay_room"`. |
| `RP_ROOM_SLOT_CAP` or `RP_ROOM_SLOT_OUT_OF_RANGE` | Attempted to seat `> 4` personas in a single RP room (`HEAV3NS-CLIENT` displays 4 cast slots `0..=3`) | Use a 2–4 persona cohort (e.g., `velder_mystery_salon`, `model_mirror_experiment`, `hearthfire_storytellers`) or populate multiple RP rooms. |
| Agent stays seated (`reflex_reason: "rp_room_slot_seated"`, `move_x: 0`) | `ZoneContainmentPolicy::RpRoomSlotOnly` is active by default for initial tests | Expected! Harnesses stay seated in RP room slots and communicate via chat, emotes, whispers, poses, dice, and story choices. |

## Verification
- `cargo test --test roleplay_emergence test_rp_room_slot_only_policy_blocks_towns_sparring_pvp_and_dungeons`
- `cargo test --test roleplay_emergence test_live_server_rp_room_population_enforces_four_slots_and_blocks_sparring_rooms`

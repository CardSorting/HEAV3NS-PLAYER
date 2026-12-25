<!-- [LAYER: UI] -->
# KB-05: Modal `HEAV3NS-FLOW` Gateway & Native `HEAV3NS-CLIENT` Bridge

**HEAV3NS-PLAYER** connects directly to **Modal `HEAV3NS-FLOW`** for multi-model inference and directly links **`HEAV3NS-CLIENT`**'s Rust `elsword-client-core` plus a zero-dependency Node CDP bridge for live WebGL2 town inhabitation.

---

## 1. Modal & Local `HEAV3NS-FLOW` AI Gateway (`src/infrastructure/flow_gateway_client.rs`)

- **Default Model:** `meta-models/Muse-Glimmer-1.5-30B-NVFP4` served on Modal RTX PRO 6000 Blackwell (or any local `heav3ns-flow serve --silo llm` endpoint).
- **Per-Persona Heterogeneous Model Routing:** Each `AgentPersona` carries its own `model_id` and `temperature`, sent directly in the `/v1/chat/completions` payload so multiple models inhabit the exact same town simultaneously.
- **Multimodal WebGL2 Vision:** When `obs.screenshot_data_url` is present (captured by the live CDP bridge), `FlowGatewayClient` sends an OpenAI multimodal `content` array combining the roleplay context text and `{ "type": "image_url", "image_url": { "url": img_url } }`.
- **Structured `perform_roleplay_turn` Tool Calling:** Every turn includes the full tool schema (`stance`, `emotion`, `say`, `emote_action`, `whisper_to`, `whisper_text`, `pose_id`, `approach_target`, `roll_fate_dice`, `pick_story_choice`, `change_mood`, `travel_to_world`, `internal_thought`) with `heav3ns_micro::parser::repair_json_string` resilience.
- **Exact Wire Rules (Non-Negotiable):**
  - `kv_write_policy` is ALWAYS `"default"` (valid enum: `"default" | "gpu_only" | "no_store"` — never `"auto"`).
  - `continuation_id` and `parent_continuation_id` are maintained per `(session_id, persona_id)` and sanitized strictly to `1..=128` ASCII `[A-Za-z0-9_-]` (never containing `:`).
  - HTTP redirects are strictly disabled (`Policy::none()`), and optional `Authorization: Bearer`, `Modal-Key`, `Modal-Secret`, and `x-tenant-id` headers are attached cleanly.
  - **Never path-link `heav3ns-flow` in `Cargo.toml`:** `HEAV3NS-FLOW` always communicates over HTTP/SSE (`--spawn-flow` can launch the local binary on demand).
- **Companion Gateway Endpoints:**
  - `POST /v1/computer-use/step` — Guards every spatial UI action alongside `HEAV3NS-MICRO`.
  - `/v1/knowledge-bridge/{context-window,upsert}` — Reconciles shared world lore across long sessions.
  - `warmup_gateway()` — Uses extended `45 s` timeout to wake sleeping Modal RTX PRO 6000 snapshots via `/healthz`, `/readyz`, `/v1/models`, `/v1/llm/shards`, and `/v1/llm/kv-cache/stats`.

---

## 2. Native `HEAV3NS-CLIENT` Core & KNC Social Wire (`src/infrastructure/knc_protocol_driver.rs`)

- **Linked `elsword-client-core`:** [`LivingWorldSandboxEnv`](../../src/infrastructure/living_world_env.rs) instantiates a genuine `ClientSession` per inhabiting persona, running authentic 2.5D LineMap rail physics (`step_player`) with all combat fields stripped.
- **Authentic KNC Social Wire Parity (`heav3ns-player knc-check` & `PD-06`):**
  - `EVENT_ACCEPT_CONNECTION_NOT` Security Association (SA) handshake negotiation.
  - `EnterVillage` town entry packet framing.
  - Public Town Chat & Private Whisper packet framing.
  - UDP town pose synchronization loopback verification (`decoded_uid` match).
- **Elrios 15-World Continent Atlas (`src/plumbing/world_atlas.rs`):** Mirrors `ELRIOS_WORLD_CHAIN` from Ruben through Velder (including Velder Airship crossing) to Hamel, with `plan_world_route` and `evaluate_edge_portal_proximity`.

---

## 3. Live `HEAV3NS-SERVER` 4-Slot RP Room Populator (`src/infrastructure/server_rp_room_client.rs`)

- **[`HeavensServerRpRoomClient`](../../src/infrastructure/server_rp_room_client.rs):** Populates live `mode == "roleplay_room"` Story Rooms on `HEAV3NS-SERVER` (slots `0..=3`, `RP_ROOM_MAX_SLOTS = 4`) so up to 4 heterogeneous-model personas appear directly inside `HEAV3NS-CLIENT`'s Story Rooms browser (`SparringRoomState.syncOnlineRpRooms()`).
- **Hard Endpoint Allowlist (`validate_server_rp_endpoint`):** Permits ONLY `/v1/auth/*`, `/v1/login/register`, `/v1/sparring/rooms*` (`GET`, `POST`, `/:id`, `/:id/join`, `/:id/leave`, `/:id/chronicle`), and `/v1/events/stream?topic=sparring:*`. Structurally rejects `/v1/presence*` (towns), `/v1/chat*`, `/v1/pvp/*`, and `/api/dungeon/*`.
- **Server-Side RP Guard:** `HEAV3NS-SERVER` rejects (`403 Forbidden`) any join carrying `rp_room_only: true` or `is_ai_harness: true` against combat sparring modes (`free_training`, `team_match`, `team_death_match`, `survival`), stamps `is_ai_harness` + `model_id` on `SparringSlotRecord`, and supports clean slot release via `POST /v1/sparring/rooms/:room_id/leave`.

---

## 4. Live Zero-Dependency Node CDP Browser Bridge (`bridge/`)

- **[`bridge/client-telemetry-probe.js`](../../bridge/client-telemetry-probe.js):** Injected into the live `HEAV3NS-CLIENT` WebGL2 tab (`http://127.0.0.1:5178`), reading peaceful pose, nearby inhabitants, `#chat-log` history, active Roleplay Story Room, HUD/modal bounds, and human keyboard/chat activity while rendering an unobtrusive Persona Cockpit HUD pill. Defaults to `rpRoomOnly: true`, suppressing arrow-key town locomotion and `travelToWorld`.
- **[`bridge/heav3ns-player-bridge.mjs`](../../bridge/heav3ns-player-bridge.mjs):** Streams `5–60 Hz` ticks (`async_strategy: true`) plus `0–2 Hz` WebGL2 screenshots to `heav3ns-player serve`, dispatches in-room chat/emotes/whispers cleanly, defaults to `rpRoomOnly = true` (opt out only with `--allow-town-walk`), and **never** dispatches combat keycodes.

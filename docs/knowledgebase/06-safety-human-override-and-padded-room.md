<!-- [LAYER: UI] -->
# KB-06: Peaceful Safety, 0ms Human Override & Padded Room Containment

**HEAV3NS-PLAYER** combines hard peaceful-boundary invariants, instant human control priority, zero-trust prompt/secret defenses, and dry-run rehearsal gates so autonomous personas remain safe, expressive, and predictable in live worlds.

---

## 1. Hard Zero-Combat Peaceful Boundary

Both the `CORE` reflex loop ([`social_reflex.rs`](../../src/core/social_reflex.rs)) and the `INFRASTRUCTURE` physics boundary ([`living_world_env.rs`](../../src/infrastructure/living_world_env.rs)) structurally eliminate combat:
- `PlayerInput.attack_z = false`, `attack_x = false`, `skill_slot = 0`, `awake = false`, `refill_mp = false`, `mp_delta = 0.0`.
- Verified continuously by Flight Check `RP-02` and `test_all_eight_heroes_inhabit_peacefully_with_zero_combat_keys`.

---

## 2. 0ms Human Override & 5-Stop `RoleplayPosture`

1. **Instant `0 ms` Human Override:** The first branch in [`SocialReflexController::decide_with_priors`](../../src/core/social_reflex.rs) checks `obs.human_input_detected` (merged with `harness.human_override_latched`). When true, movement is zeroed (`move_x = 0`, `jump = false`, `sprint = false`), social dispatch is empty, `human_yielded = true`, and `reflex_reason = "human_override_yield"`.
2. **5-Stop Social Autonomy Dial (`RoleplayPosture`):** `ObserveOnly` → `WhisperDraft` → `EmoteAndWander` → `RoleplayActive` → `WorldAutonomous` gates movement, emotes/poses, public/whisper chat, spatial UI, and world portal travel independently.
3. **Exactly-Once Social Dispatch:** `last_dispatched_directive_ms` ensures each `RoleplayDirective` emits its chat line, whisper, emote, or d20 dice roll **once** even while the reflex loop ticks at `60 Hz` (zero chat spam).

---

## 3. `TITAN-FIREWALL`, Secret Redaction & 5-Tier `PaddedRoomManager`

Every overheard utterance or memory write entering a character silo ([`character_silo_state.rs`](../../src/infrastructure/character_silo_state.rs), [`persona_silo_pool.rs`](../../src/infrastructure/persona_silo_pool.rs)) passes through three layers:
1. **`TITAN-FIREWALL` Stage 1:** Rejects ChatML/system delimiter injection (`<|im_start|>`, `<|system|>`, `ignore previous instructions`) and Trojan Source bidirectional Unicode overrides (`\u{202E}`, `\u{2066}`..`\u{2069}`).
2. **`DeterministicSecretRedactor`:** Scrubs API keys, bearer tokens, and credential patterns before persistence so leaked secrets never enter character memories or `GLXB` v2 shards.
3. **5-Tier Padded Room Containment Ladder (`PaddedRoomManager`):**
   ```text
   Nominal -> Monitored -> Restricted -> Quarantined -> Frozen
   ```
   - Repeat firewall violations automatically escalate *only* the affected persona's silo.
   - `Quarantined` / `Frozen` silos enforce silent hold (blocking unsafe outbound generation/memory contamination) while healthy companions continue roleplaying undisturbed.
   - Operators inspect containment via `GET /v1/player/silos/:persona_id` or MCP `govern_silo_containment` and restore trust explicitly via `POST /v1/player/silos/:persona_id/release` with an audited operator note.

---

## 4. Pencil-First Draft Preview & Outcome-Verified CUA Settlement

- **Pencil-First Draft Preview ([`pencil_preview.rs`](../../src/core/pencil_preview.rs)):** Adapts `HEAV3NS-MICRO`'s `SessionVfs` dry-run pattern to check a candidate line's Jaccard lexical novelty, repetition risk, pose validity, and 2.5D walk end-position before emitting live (`heav3ns-player preview`, `POST /v1/player/preview-draft`, MCP `preview_roleplay_draft`).
- **Outcome-Verified Social CUA Batch Settlement ([`cua_settlement.rs`](../../src/core/cua_settlement.rs), [`harness_scene_runner.rs`](../../src/core/harness_scene_runner.rs)):** Deduplicates repeated canonical HUD claims, computes `StateDeltaProof` across transitions, and immediately halts (`CUA_BATCH_STALE_SOM_HALT`) if a raw `som_id` is targeted after a modal or world change invalidated screen coordinates.

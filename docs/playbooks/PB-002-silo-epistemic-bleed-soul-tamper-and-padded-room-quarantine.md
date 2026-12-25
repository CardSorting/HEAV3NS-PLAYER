<!-- [LAYER: UI] -->
# PB-002: Silo Epistemic Bleed, Soul Tamper & Padded Room Quarantine

## Trigger Conditions
- A persona falls silent because its silo escalated to `Quarantined` or `Frozen` under `PaddedRoomManager`.
- `POST /v1/player/silos/verify` reports `all_chains_verified: false`, `all_souls_verified: false`, or `zero_cross_persona_leakage: false`.
- `TITAN-FIREWALL` logs blocked prompt-injection or Trojan Source Unicode attempts on overheard chat.

## Diagnosis
1. Run full cryptographic silo verification and inspect the affected character:
   ```bash
   curl -s -X POST http://127.0.0.1:8095/v1/player/silos/verify
   curl -s http://127.0.0.1:8095/v1/player/silos/<persona_id>
   ```
2. Check if any malicious text attempted to enter the public `WorldChronicleBlackboard`:
   ```bash
   curl -s http://127.0.0.1:8095/v1/player/chronicle
   ```

## Recovery Procedure
1. **Expected `TITAN-FIREWALL` Escalation (Hostile Overheard Chat):**
   - Confirm healthy companions are unaffected (Padded Room containment is strictly per-persona).
   - If containment needs manual escalation while investigating:
     ```bash
     curl -X POST http://127.0.0.1:8095/v1/player/silos/<persona_id>/quarantine \
       -H 'Content-Type: application/json' \
       -d '{"min_tier":"quarantined","reason":"operator_review_in_progress"}'
     ```
   - Once the hostile input source is cleared, release the silo with an audited operator note:
     ```bash
     curl -X POST http://127.0.0.1:8095/v1/player/silos/<persona_id>/release \
       -H 'Content-Type: application/json' \
       -d '{"operator_note":"Verified clean memory lanes; resuming peaceful roleplay"}'
     ```
2. **Soul Vault Tamper or Stream Chain Corruption (`all_souls_verified: false` or `all_chains_verified: false`):**
   - **Fail-Closed Rule:** Do NOT release a silo whose SHA-256 stream chain or FNV-1a `SoulProfile` failed verification.
   - Restore clean silos from the latest verified Arbiter DR backup via [PB-003](PB-003-wal-corruption-glxb-shard-recovery-and-arbiter-silo-dr.md) (`POST /v1/player/silos/dr/recover`) or rewind to the last clean `RWND` checkpoint (`POST /v1/player/rewind/restore`).

## Verification
- `POST /v1/player/silos/verify` returns `all_chains_verified=true`, `all_shard_pools_verified=true`, `all_souls_verified=true`, and `zero_cross_persona_leakage=true`.
- `cargo test --test silo_and_memory` passes `7/7`.

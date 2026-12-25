<!-- [LAYER: UI] -->
# PB-005: Narrative Phase Gate Failure, Remediation & Checkpoint Pinning

## Trigger Conditions
- `GET /v1/player/phases` shows the active phase stuck in remediation or not advancing past `phase-1`..`phase-3`.
- A character cannot recall a prior chapter's events from its `GLXB` v2 context pool (`query_character_context_pool`).
- A host restart interrupts an active story arc mid-phase.

## Diagnosis
1. Inspect the active crash-persistent `NarrativePhasePlan` and every character's `GLXB` v2 archive summary:
   ```bash
   curl -s http://127.0.0.1:8095/v1/player/phases
   curl -s http://127.0.0.1:8095/v1/player/silos/<persona_id>/pool
   ```
2. Query pinned `LUMI-CONTEXT/1` checkpoints for a character:
   ```bash
   curl -s -X POST http://127.0.0.1:8095/v1/player/silos/<persona_id>/pool/query \
     -H 'Content-Type: application/json' \
     -d '{"query":"LUMI-CONTEXT","limit":8}'
   ```

## Recovery Procedure
1. **Verify Silo Health Before Rolling Phase-4 Exit Gate:**
   - `phase-4` requires `all_chains_verified && zero_cross_persona_leakage`. If a silo is quarantined or unverified, resolve via [PB-002](PB-002-silo-epistemic-bleed-soul-tamper-and-padded-room-quarantine.md) first.
2. **Advance Active Phase with Explicit Evidence:**
   - Once exit criteria are satisfied, advance via HTTP or MCP (`auto_roll_narrative_phases`), which automatically pins `LUMI-CONTEXT/1` checkpoints into all participating characters' `GLXB` v2 shard pools:
     ```bash
     curl -s -X POST http://127.0.0.1:8095/v1/player/phases/advance \
       -H 'Content-Type: application/json' \
       -d '{"gate_passed":true,"evidence":"Verified midpoint whisper & bond milestones","tick":120}'
     ```
3. **Crash Recovery After Unexpected Process Restart:**
   - `FileNarrativePhaseStore` persists every transition to `<data-dir>/narrative_phases.jsonb`. Restarting `heav3ns-player serve` with the same `--data-dir` reloads the exact active phase, milestone statuses, and token budget automatically.

## Verification
- `cargo run --quiet -- phases --story tpl_velder_shadows --rounds 6` exits `0` with all 4 phases completed and `all_shard_pools_verified=true`.
- `cargo run --quiet -- audit --data-dir .heav3ns-player-data/phases-cli` reports `plain_json_files=0` and `clean=true`.

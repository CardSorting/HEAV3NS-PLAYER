<!-- [LAYER: UI] -->
# PB-003: WAL Corruption, `GLXB` v2 Shard Recovery & Arbiter Silo DR

## Trigger Conditions
- `heav3ns-player audit --data-dir <dir>` exits non-zero, reports `plain_json_files > 0`, or fails with `PlayerError::WalCorruption`.
- `POST /v1/player/silos/verify` reports `all_shard_pools_verified: false`.
- `POST /v1/player/silos/dr/scrub` detects a corrupted `.jsonb` backup.

## Diagnosis
1. Run the offline binary storage audit and check for any stray plain `.json` files:
   ```bash
   cargo run --quiet -- audit --data-dir .heav3ns-player-data
   find .heav3ns-player-data -name "*.json"
   ```
2. Inspect `GLXB` v2 shard pool summaries and scrub the Arbiter DR vault:
   ```bash
   curl -s http://127.0.0.1:8095/v1/player/silos/<persona_id>/pool
   curl -s -X POST http://127.0.0.1:8095/v1/player/silos/dr/scrub
   ```

## Recovery Procedure
1. **Torn Final WAL Tail (Unclean Process Kill / Power Loss):**
   - `BinaryReplayLedger::open` automatically snips incomplete trailing EOF bytes (`dropped_tail_bytes > 0`) while keeping every prior CRC32-verified frame intact. Re-run `audit` to confirm clean state.
2. **Middle-Record WAL Corruption or Sequence Anomaly:**
   - **Fail-Closed Rule:** Never ignore middle-frame CRC32 corruption (`WAL_MIDDLE_CORRUPTION`). Move the damaged `replay.hplr` aside for forensics, verify silos via DR scrub, and start a fresh ledger cleanly.
3. **Corrupt Silo or `GLXB` v2 Shard Recovery via Arbiter DR (`ADR-0022`):**
   - Scrub all backups first, then recover from the latest verified SHA-256 `.jsonb` snapshot:
     ```bash
     curl -s -X POST http://127.0.0.1:8095/v1/player/silos/dr/scrub
     curl -s -X POST http://127.0.0.1:8095/v1/player/silos/dr/recover
     ```
   - Take a fresh verified baseline snapshot immediately after recovery:
     ```bash
     curl -s -X POST http://127.0.0.1:8095/v1/player/silos/dr/snapshot \
       -H 'Content-Type: application/json' \
       -d '{"label":"post_recovery_baseline"}'
     ```
4. **Stray Plain `.json` File Detected:**
   - Remove any manually dropped `.json` file from `<data-dir>` (all `HEAV3NS-PLAYER` writers emit `.hplr` or `.jsonb` only) and re-run `audit`.
5. **Bounded `GLXB` v2 Pool Maintenance (High Disk Usage):**
   - Run a bounded TTL/byte sweep that preserves pinned `LUMI-CONTEXT/1` anchors:
     ```bash
     curl -s -X POST http://127.0.0.1:8095/v1/player/silos/<persona_id>/pool/sweep \
       -H 'Content-Type: application/json' \
       -d '{"max_age_ms":86400000,"max_batches":64,"max_bytes":1048576}'
     ```

## Verification
- `cargo run --quiet -- audit --data-dir <dir>` exits `0` (`plain_json_files=0`, `dropped_tail_bytes=0`, `clean=true`).
- `POST /v1/player/silos/verify` and `POST /v1/player/silos/dr/scrub` both report zero errors.

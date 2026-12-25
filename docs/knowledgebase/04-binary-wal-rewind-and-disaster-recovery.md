<!-- [LAYER: UI] -->
# KB-04: Binary WAL, Branchable Rewind CAS & Arbiter DR

**HEAV3NS-PLAYER** enforces a strict **Zero Plain `.json` Storage Law** across all runtime data directories — uniting CRC32-authenticated binary WAL frames, binary `.jsonb` persistence, atomic world+silo time-machine rewind, and Arbiter SHA-256 Disaster Recovery.

---

## 1. `HPLR\x01` Binary WAL & 4-Case Crash Recovery

Implemented in [`binary_wal_codec.rs`](../../src/plumbing/binary_wal_codec.rs) and [`binary_replay_ledger.rs`](../../src/infrastructure/binary_replay_ledger.rs):

- **Frame Wire Format:** `magic ("HPLR\x01")` + `seq (u64)` + `kind (u8)` + `payload_len (u32)` + `payload` + `crc32 (u32)` (IEEE CRC32 in [`crc32.rs`](../../src/plumbing/crc32.rs)).
- **Event Kinds:** `ReplayTickRecord`, `RoleplayTurn`, `SocialLegion`, `PencilPreview`, `SpatialUi`, and `Rewind`.
- **Strict 4-Case Crash Recovery Matrix** (verified by `test_binary_wal_four_case_crash_recovery_and_zero_json_audit` in [`tests/integration_harness.rs`](../../tests/integration_harness.rs)):
  1. **Clean WAL:** Replays every frame with `dropped_tail_bytes = 0`.
  2. **Torn Final EOF Tail (Power Loss):** Safely truncates only the incomplete trailing frame, preserving 100% of previously committed frames.
  3. **Middle-File Byte Corruption:** Fails closed immediately with `PlayerError::WalCorruption` so corrupted history is never silently accepted.
  4. **Sequence Discontinuity / Duplicate Sequence:** Fails closed immediately to prevent silent replay forks.

---

## 2. Binary `.jsonb` Persistence & Zero Plain `.json` Audit

Every durable state artifact under `<data-dir>` uses binary framing:
- `replay.hplr` — CRC32 `HPLR\x01` WAL.
- `silos/<persona_id>.jsonb` — Silo memory, Soul Vault seal, Padded Room tier, and SHA-256 stream heads.
- `silos/pools/<persona_id>/{manifest,shard_0000..0007}.jsonb` — Zlib-compressed `GLXB` v2 archives.
- `world_chronicle.jsonb` — Public chronicle blackboard.
- `narrative_phases.jsonb` — Crash-persistent auto-rolling narrative phase plan.
- `dr_vault/dr_*.jsonb` — SHA-256 verified Arbiter Disaster Recovery bundles.

Run `cargo run --quiet -- audit --data-dir <dir>` (or `harness.audit_zero_plain_json()`) at any time to confirm `plain_json_files=0` and `clean=true`.

---

## 3. Atomic `RWND` World+Silo Time-Machine Rewind CAS

To observe "what-if" alternate story branches without **future memory bleed**, [`harness_orchestrator.rs`](../../src/core/harness_orchestrator.rs) wraps both world state and all cognitive silos inside a single content-addressed SHA-256 checkpoint managed by [`MicroSpatialAdapter`](../../src/infrastructure/micro_spatial_adapter.rs):

```text
[ "RWND" (4B) | env_len (u32 LE) | LivingWorldRewindBlob bytes | PersonaSiloPool snapshot bytes ]
```

- **`save_rewind_checkpoint`:** Captures 2.5D positions, chat log, relationships, room mood, story chapter, AND every character's private silo memories into one SHA-256 CAS entry.
- **`restore_rewind_checkpoint`:** Atomically restores both `LivingWorldSandboxEnv` and `PersonaSiloPool` back to that exact frame — verified by `test_time_machine_rewind_eliminates_future_memory_bleed_and_http_silo_endpoints`.

---

## 4. Arbiter `SiloDrVault` (`ADR-0022`)

[`silo_dr_vault.rs`](../../src/infrastructure/silo_dr_vault.rs) provides operator-grade disaster recovery over all character cognitive silos:
- **`create_dr_backup(label)`:** Writes an atomic `.jsonb` snapshot with SHA-256 digest metadata (`POST /v1/player/silos/dr/snapshot` or MCP `silo_disaster_recovery`).
- **`scrub_dr_backups()`:** Re-hashes every backup on disk, flagging any bit-rot or tampered files (`POST /v1/player/silos/dr/scrub`).
- **`recover_latest_dr_backup()`:** Restores the newest verified backup across the entire `PersonaSiloPool` (`POST /v1/player/silos/dr/recover`).

<!-- [LAYER: UI] -->
# Operational Playbooks & Runbooks (`PB-001`–`PB-008`)

Deterministic step-by-step triage, incident recovery, and observatory experiment runbooks for **HEAV3NS-PLAYER**.

| Playbook | Symptom / Operational Trigger | Primary Surface |
| :--- | :--- | :--- |
| [PB-001](PB-001-modal-heav3ns-flow-warmup-auth-and-offline-fallback-triage.md) | Modal `HEAV3NS-FLOW` cold timeout, HTTP `401`/`403`/`502`, unexpected `local-persona-fallback`, or `0` cached KV tokens | `FlowGatewayClient`, Modal RTX PRO 6000, KV Prefix Chaining |
| [PB-002](PB-002-silo-epistemic-bleed-soul-tamper-and-padded-room-quarantine.md) | `TITAN-FIREWALL` block, character stuck in `Quarantined`/`Frozen`, Soul Vault mismatch, or whisper audit alert | `PersonaSiloPool`, `PaddedRoomManager`, `SoulProfile`, `WorldChronicleBlackboard` |
| [PB-003](PB-003-wal-corruption-glxb-shard-recovery-and-arbiter-silo-dr.md) | `WAL_MIDDLE_CORRUPTION`, `plain_json_files > 0`, corrupt `GLXB` v2 shard, or silo loss requiring Arbiter DR | `BinaryReplayLedger`, `PersonaContextPool`, `SiloDrVault`, Rewind CAS |
| [PB-004](PB-004-live-cdp-browser-bridge-human-override-and-cua-settlement-triage.md) | CDP target not found, browser tab frozen on Human Override, `CUA_BATCH_STALE_SOM_HALT`, or missing HUD pill | `bridge/heav3ns-player-bridge.mjs`, `SocialReflexController`, `CuaSettlement` |
| [PB-005](PB-005-narrative-phase-gate-failure-remediation-and-checkpoint-pinning.md) | Narrative phase stalled in remediation, missing `LUMI-CONTEXT/1` shard checkpoint, or custom arc reset | `NarrativePhaseEngine`, `FileNarrativePhaseStore`, `PersonaContextPool` |
| [PB-006](PB-006-cross-model-emergence-experiment-setup-and-divergence-analysis.md) | Setting up controlled multi-model & `model_mirror_experiment` runs, inspecting transcripts & divergence notes | `CohortFactory`, `LivingWorldSandboxEnv`, `EmergenceReport`, `--transcript` |
| [PB-007](PB-007-joyzoning-docs-check-flight-suite-and-preflight-doctor-triage.md) | `heav3ns-flow joy check` violation, `SPI-203` Fat Module, `docs-check` broken link, `doctor` or `flight` failure | 5-Zone Joyzoning, `MEOW-JOY`, Preflight Doctor, Flight Suite |
| [PB-008](PB-008-rp-room-slot-only-population-and-zone-containment-triage.md) | Populating live 4-slot `HEAV3NS-SERVER` RP rooms (`populate-room`), `RP_ROOM_ONLY_BLOCKED`, or HTTP `403` sparring-room reject | `HeavensServerRpRoomClient`, `rp_room_policy`, `HEAV3NS-SERVER` & `HEAV3NS-CLIENT` |

<!-- [LAYER: UI] -->
# ADR-0007: `TITAN-FIREWALL`, 5-Tier `PaddedRoomManager` Containment Ladder, 5-Stop Posture & 0ms Human Override

- **Status**: Accepted (Phases P3, P5)
- **Origin Strategies**: `HEAV3NS-MICRO` `TITAN-FIREWALL` (`G69`), `PaddedRoomManager` (`G180`), `SessionVfs` Pencil Preview

## Context

In open multi-agent and human-populated social plazas, an inhabiting persona may overhear adversarial prompt injections, Trojan Source bidirectional Unicode, or accidental secrets — and an autonomous agent sharing a live browser tab can easily fight human keyboard inputs or spam chat at `60 Hz`.

## Decision

1. **0ms Human Override & 5-Stop `RoleplayPosture`:** Evaluate `obs.human_input_detected || harness.human_override_latched` first inside [`SocialReflexController`](../../src/core/social_reflex.rs), immediately zeroing movement and social dispatch (`human_yielded = true`). Gate capabilities incrementally across `ObserveOnly → WhisperDraft → EmoteAndWander → RoleplayActive → WorldAutonomous`, with exactly-once dispatch per directive timestamp.
2. **`TITAN-FIREWALL` + `DeterministicSecretRedactor`:** Screen every incoming memory write and overheard line before silo ingestion; reject ChatML/system injection markers and Trojan bidirectional Unicode (`\u{202E}`, `\u{2066}`..`\u{2069}`), and redact secret/token patterns deterministically.
3. **5-Tier `PaddedRoomManager` Containment Ladder:** Automatically escalate repeat violations per character along `Nominal → Monitored → Restricted → Quarantined → Frozen` without impacting healthy companions; require explicit audited operator release (`POST /v1/player/silos/:persona_id/release`) to return to `Nominal`.
4. **Pencil-First Draft Preview & CUA Settlement:** Offer dry-run novelty/pose validation ([`pencil_preview.rs`](../../src/core/pencil_preview.rs)) and canonical dedup + stale-`som_id` halt ([`cua_settlement.rs`](../../src/core/cua_settlement.rs)).

## Consequences

- **Positive:** A single poisoned or misbehaving persona is silently contained without disrupting the plaza, and human players always retain effortless instant control.
- **Trade-off:** Quarantined personas remain silent until an operator inspects and releases their silo.

## Verification

- `cargo test --test silo_and_memory test_titan_firewall_blocks_prompt_injection_and_trojan_unicode_in_silos`
- `cargo test --test silo_and_memory test_glxb_v2_sharded_context_pool_padded_room_ladder_and_auto_roll_phases`
- `cargo run --quiet -- flight` (`RP-03`, `RP-07`, `RP-08`)

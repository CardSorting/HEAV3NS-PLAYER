<!-- [LAYER: UI] -->
# ADR-0003: Hermetic Per-Character Cognitive Silos, 4 Epistemic SHA-256 Lanes, Pyramid Compression & 8-Shard `GLXB` v2 Pools

- **Status**: Accepted (Phase P5)
- **Origin Strategies**: `HEAV3NS-MICRO` `BotRuntimePool` (`G1`/`G175`), `LUMI-MEMORY/1`, `TenantStreamSeal` (`G177`/`G179`), Pyramid Stitch (`G111`–`G118`), `GLXB` v2 Shards (`G119`–`G126`)

## Context

Sharing a single flat chat history across all inhabiting agents causes telepathic leakage of private whispers and inner monologues, breaks Modal GPU KV prefix caching whenever different personas interleave, and causes long-session identity amnesia once context windows fill.

## Decision

1. **Bounded LRU `PersonaSiloPool`:** Allocate an isolated [`CharacterSiloState`](../../src/infrastructure/character_silo_state.rs) per character owning its own `LUMI-MEMORY/1` `MemoryStore`, FNV-1a `SoulProfile` vault, `ToolLoopBreaker` (`G1`), `ArenaAllocator`, `TacticalContextHysteresis`, and `last_chronicle_epoch`.
2. **4 SHA-256 Hash-Chained Epistemic Lanes:** Physically separate `PublicWitnessed`, `PrivateWhisper`, `InnerMonologue`, and `EpisodicVault`. Whispers are routed exclusively to sender and recipient silos; `InnerMonologue` never leaves its owner silo.
3. **Model-Calibrated Budgeting & Pyramid Stitch Compression:** Compute per-model context budgets (`ContextBudgetInfo::calculate_for_model`) and compress older turns via [`compress_and_stitch_prompt`](../../src/plumbing/silo_memory_math.rs) while preserving pinned identity & agenda anchors verbatim.
4. **8-Shard `GLXB` v2 Compressed Context Pools:** Spill consolidated memories and `LUMI-CONTEXT/1` phase checkpoints into per-character FNV-1a zlib-compressed `.jsonb` shards (`manifest.jsonb` + `shard_0000..0007.jsonb`) with SHA-256 verification and anchor-aware recall.

## Consequences

- **Positive:** Cryptographically verifiable zero cross-persona telepathy, high Modal KV cache locality per character, and zero long-session amnesia with bounded disk footprints.
- **Trade-off:** Requires explicit consolidation and sweep endpoints (`/v1/player/silos/:persona_id/{consolidate,pool/sweep}`) for long-lived worlds.

## Verification

- `cargo test --test silo_and_memory` (`7/7 PASS`)
- `cargo run --quiet -- silos` (`all_chains_verified=true`, `all_shard_pools_verified=true`, `all_souls_verified=true`, `zero_cross_persona_leakage=true`)

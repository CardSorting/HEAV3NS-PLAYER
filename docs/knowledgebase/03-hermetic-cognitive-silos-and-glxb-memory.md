<!-- [LAYER: UI] -->
# KB-03: Hermetic Cognitive Silos & `GLXB` v2 Memory

Adapting `HEAV3NS-MICRO`'s cognitive isolation methodologies (`BotRuntimePool`, `LUMI-MEMORY/1`, `GLXB` v2 sharding, `SoulProfile`, `TacticalContextHysteresis`, and Pyramid Stitch Compression), every inhabiting persona in **HEAV3NS-PLAYER** owns an isolated cognitive silo with zero cross-persona telepathy.

---

## 1. Per-Character Silo Anatomy (`PersonaSiloPool` + `CharacterSiloState`)

Managed inside a bounded LRU pool ([`persona_silo_pool.rs`](../../src/infrastructure/persona_silo_pool.rs), [`character_silo_state.rs`](../../src/infrastructure/character_silo_state.rs)):

| Component | `HEAV3NS-MICRO` Lineage | Role Inside Each Character Silo |
| :--- | :--- | :--- |
| **Private `MemoryStore` (`LUMI-MEMORY/1`)** | `heav3ns-micro::memory` | Stores pinned `CoreIdentity` & `secret_agenda` anchors plus subjective episodic, semantic, and relationship impressions |
| **4 Epistemic SHA-256 Stream Chains** | `TenantStreamSeal` (`G177`/`G179`) | Independent hash-chained logs for `PublicWitnessed`, `PrivateWhisper`, `InnerMonologue`, and `EpisodicVault` |
| **FNV-1a `SoulProfile` Integrity Vault** | `SoulProfile` sealing | Seals the character's core identity, archetype, traits, and `secret_agenda` so memory tampering is detected immediately |
| **Private `TacticalContextHysteresis`** | 4-Breakpoint KV Hysteresis | Preserves stable prefix anchors (`CoreIdentity`, `ActiveScene`, `RecentTurns`, `VolatileTail`) per character so Modal FP8 KV cache hits stay high |
| **Per-Silo `ToolLoopBreaker` (`G1`)** | `heav3ns-micro` LoopBreaker | Stops an individual character from repeating identical social actions or speech loops without affecting other inhabitants |
| **Per-Silo `ArenaAllocator`** | Scoped scratch arena | Bounds per-turn prompt assembly memory strictly inside the owner silo |
| **`last_chronicle_epoch` Cursor** | Delta Blackboard (`G15`–`G18`) | Pulls only strictly-public town announcements published since this character's last turn |
| **Persistent PAD `AffectiveState` & `ConversationalThread`s** | Mehrabian PAD + Stanford Reflections ([`affect_and_rhythm.rs`](../../src/plumbing/affect_and_rhythm.rs)) | Tracks continuous `(valence, arousal, dominance)`, `social_energy`, unresolved whispers/questions, bounded `<= 512` `seen_chat_seqs` dedup, and distills Stanford-style character reflections on consolidation |

---

## 2. Strict Epistemic Boundary Rules

1. **Public Witnessing (`PublicWitnessed`):** Public town chat, `/me` emotes, d20 fate rolls, and story branch choices enter the silos of inhabitants present in the room.
2. **Private Whispers (`PrivateWhisper`):** A `/w` whisper from A to B is recorded **strictly** in A's and B's silos. Third parties (C, D, ...) receive `0` bytes — verified automatically by `test_epistemic_whisper_isolation_and_zero_cross_persona_telepathy` in [`tests/silo_and_memory.rs`](../../tests/silo_and_memory.rs).
3. **Inner Monologue (`InnerMonologue`):** Each persona's `internal_thought` stays sealed inside its own silo and is never broadcast to `WorldObservation` or `WorldChronicleBlackboard`.
4. **World Chronicle Blackboard (`WorldChronicleBlackboard`):** [`world_chronicle_blackboard.rs`](../../src/infrastructure/world_chronicle_blackboard.rs) enforces a strict public-only filter — rejecting any entry tagged as whisper/secret/inner monologue before assigning a monotonic epoch.

---

## 3. Model-Calibrated Prompt Budgeting & Pyramid Stitch Compression

Before invoking Modal `HEAV3NS-FLOW`, [`strategy_planner.rs`](../../src/core/strategy_planner.rs) calls [`silo_memory_math.rs`](../../src/plumbing/silo_memory_math.rs):
- **`ContextBudgetInfo::calculate_for_model`:** Computes exact context window, pinned anchor budget, and compression trigger thresholds tailored to the persona's assigned `model_id` (e.g., `Muse-Glimmer-1.5-30B`, `claude-sonnet-4`, `gpt-4o`).
- **Dynamic Batched & Stitched Pyramid Compression (`compress_and_stitch_prompt`, `G111`–`G118`):** When long-running roleplay transcripts grow beyond budget, older turns are compressed in bounded batches while preserving pinned `CoreIdentity`, `secret_agenda`, active `PairwiseBondSeed` hooks, and recent dialogue verbatim.

---

## 4. 8-Shard `GLXB` v2 Compressed Character Context Pools (`G119`–`G126`)

Long-term episodic memory and auto-rolled `LUMI-CONTEXT/1` phase checkpoints spill into per-character 8-shard compressed archive pools ([`persona_context_pool.rs`](../../src/infrastructure/persona_context_pool.rs)):
- **Deterministic Sharding:** Keys hash via FNV-1a across `shard_0000.jsonb`..`shard_0007.jsonb` with zlib compression and a SHA-256 verified `manifest.jsonb`.
- **Anchor-Aware Recall:** `query_character_context_pool(persona_id, query, limit)` prioritizes pinned `LUMI-CONTEXT/1` phase checkpoints and high-salience identity anchors alongside lexical matches — preventing long-session character amnesia.
- **Bounded Hygiene Sweeps:** `sweep_character_context_pool(persona_id, max_age_ms, max_batches, max_bytes)` prunes aged low-salience batches without deleting pinned anchors.

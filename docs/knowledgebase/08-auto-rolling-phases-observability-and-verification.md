<!-- [LAYER: UI] -->
# KB-08: Auto-Rolling Narrative Phases, Observability & Verification

**HEAV3NS-PLAYER** combines `HEAV3NS-MICRO`'s auto-rolling phase orchestration, parallel scout telemetry, RLVR reward scoring, zero-key self-diagnostics, and `MEOW-JOY` architectural auditing so every emergent scene and code change is empirically verifiable.

---

## 1. Auto-Rolling Narrative Phases & Milestones (`G51`–`G58`)

Implemented in [`narrative_phase_engine.rs`](../../src/core/narrative_phase_engine.rs) and persisted cleanly in binary `.jsonb` by [`phase_plan_store.rs`](../../src/infrastructure/phase_plan_store.rs):

| Phase | Default Arc Focus | Milestones | Automatic Exit-Gate Action |
| :--- | :--- | :--- | :--- |
| **`phase-1`** | Arrival, Grounding & Opening Banter | `M1.1` (silo seeding), `M1.2` (opening speech/emote) | Pins `LUMI-CONTEXT/1` checkpoint into every participating character's `GLXB` v2 shard pool & advances |
| **`phase-2`** | Secrets, Whispers & Chemistry Threads | `M2.1` (private whisper), `M2.2` (midpoint `RWND` rewind & impressions) | Pins midpoint `LUMI-CONTEXT/1` checkpoint & advances |
| **`phase-3`** | Fate Twist, Story Choice & Archival | `M3.1` (d20 dice / branch choice), `M3.2` (`GLXB` v2 shard archive) | Verifies shard archival & advances |
| **`phase-4`** | Cryptographic Audit & Chronicle Closeout | `M4.1` (full silo & chain audit), `M4.2` (sealed chronicle) | Verifies `all_chains_verified && zero_cross_persona_leakage`, seals `WorldChronicleBlackboard` |

- **Bounded Remediation:** Failed exit gates trigger bounded remediation passes rather than infinite retry loops, recording exact token budget allocations (`record_context_allocation`) and per-milestone owner persona evidence.

---

## 2. 4-Scout Parallel Social Legion & RLVR Telemetry

- **4-Scout Parallel Social Context Legion ([`social_legion.rs`](../../src/core/social_legion.rs)):** Evaluates four concurrent read-only perspectives (`SocialProximity`, `ConversationTone`, `NarrativeArc`, `WorldAtmosphere`) and fuses them into a compact `SocialLegionBrief` logged to the binary WAL (`WAL_KIND_SOCIAL_LEGION`).
- **RLVR Emergence Telemetry ([`micro_telemetry_sink.rs`](../../src/infrastructure/micro_telemetry_sink.rs)):** Bridges `SocialSceneSummary` metrics (novelty, whisper ratio, emotional/pose variance, zero combat keys, latency) into `heav3ns-telemetry` for longitudinal model evaluation.

---

## 3. Zero-Key Verification Matrix

| Suite | Scope | Exact Command | Current Gate |
| :--- | :--- | :--- | :---: |
| **Rust Unit & Integration Tests** | 4 test binaries (`integration_harness`, `joyzoning_and_invariants`, `roleplay_emergence`, `silo_and_memory`) | `cargo test -- --nocapture` | **24/24 PASS** |
| **Preflight Doctor (`PD-01`..`PD-06`)** | LineMap core, Micro substrate, Flow gateway, Binary WAL & 0 `.json`, 8-hero catalog, KNC wire | `cargo run --quiet -- doctor` | **6/6 PASS** |
| **Flight Suite (`RP-01`..`RP-10`)** | Multi-model scene, 8 heroes zero-combat, 0ms override, Rewind CAS, Legion/Silos, WAL/RLVR, Pencil, CUA batch, Story catalog, 15-world Atlas | `cargo run --quiet -- flight` | **10/10 PASS** |
| **Node Bridge Syntax Check** | Live CDP bridge + DOM/WebGL2 probe | `node --check bridge/heav3ns-player-bridge.mjs && node --check bridge/client-telemetry-probe.js` | **PASS** |
| **MEOW-JOY Architecture & Rot** | 5-Zone Joyzoning, `SPI-201` cycles, `SPI-203` `< 800`L cap, Repo Rot | `heav3ns-flow joy check . --rot --theme zenith` | **`SOVEREIGN` · `100.0% SPOTLESS`** |
| **MEOW-JOY Doc Sovereignty** | `<!-- [LAYER: UI] -->` headers & internal link verification | `heav3ns-flow joy docs-check .` | **PASS (`0` issues)** |

<!-- [LAYER: UI] -->
# Maintainer Mental Models & Hands-On First-Day Drills

> **Goal:** Turn a first-time contributor into a confident `HEAV3NS-PLAYER` maintainer in **under 10 minutes**. Use the **10-Second Code Placement Tree**, run **5 real 2-minute terminal drills**, and follow the **5 Golden Pre-PR Rules**.

---

## 1. The 10-Second "Where Does My Code Go?" Decision Tree

Every file in `HEAV3NS-PLAYER` has **one exact Joyzoning floor**:

```mermaid
flowchart TD
    Start["I need to add a hero, metric, store, or route"] --> Q1{"Is it a hero blueprint/factory,<br/>pure math, codec, or gravity score?<br/>(0% I/O)"}
    Q1 -- "Yes" --> P["src/personas/ or src/plumbing/<br/>// [LAYER: PLUMBING]"]
    Q1 -- "No" --> Q2{"Is it a data struct, report,<br/>error enum, or I* Trait?<br/>(0% I/O)"}
    Q2 -- "Yes" --> D["src/domain/<br/>// [LAYER: DOMAIN]"]
    Q2 -- "No" --> Q3{"Does it touch disk (.jsonb/WAL),<br/>Modal HTTP, KNC bytes, or ClientSession?"}
    Q3 -- "Yes" --> I["src/infrastructure/<br/>// [LAYER: INFRASTRUCTURE]"]
    Q3 -- "No" --> Q4{"Does it orchestrate reflex, scenes,<br/>phases, legion, or flight checks?<br/>(0% I/O)"}
    Q4 -- "Yes" --> C["src/core/<br/>// [LAYER: CORE]"]
    Q4 -- "No" --> U["src/ui/ or bridge/ or docs/<br/>// [LAYER: UI]"]
```

### Right vs. Wrong Placement Examples

| What You Are Adding | Wrong Place (Fails Joyzoning / `SPI-203`) | Right Place |
| :--- | :--- | :--- |
| A 9th Elrios hero or custom OC factory | Hardcoding inside `src/core/harness_orchestrator.rs` | `src/personas/heroes/<name>.rs` implementing `IPersonaFactory` |
| A new cross-model emergence formula | Calling `std::fs` or putting math in `src/ui/cli.rs` | `src/plumbing/emergence_math.rs` (pure) + `src/infrastructure/living_world_analytics.rs` (assembly) |
| Persisting a new character memory index | Writing a `.json` file from `src/core/` | `src/infrastructure/` using binary `.jsonb` + `I*` trait in `src/domain/interfaces.rs` |
| A new Axum endpoint for silo telemetry | Growing `src/ui/http_api.rs` past 800 lines | Add handler in `src/ui/http_silo_routes.rs` and wire route in `src/ui/http_api.rs` |
| A new architecture doc or runbook | Omitting `<!-- [LAYER: UI] -->` on line 1 | `docs/{knowledgebase,adr,playbooks}/` with `<!-- [LAYER: UI] -->` and entry in `docs/CODE_TO_DOC_MAP.md` |

---

## 2. Five Hands-On 2-Minute Drills ("Watch It Work & Watch It Heal")

Every command runs **100% locally with zero API keys**.

### Drill 1 · Watch Pairwise Chemistry, Conversational Gravity & Cross-Model Divergence Live
- **What you're proving:** Heroes spawn with authentic lore bonds, reply dynamically by Conversational Gravity, speak in distinct character voices, and generate quantitative cross-model divergence notes.
- **Run it:**
  ```bash
  cargo run --quiet -- scene \
    --story tpl_velder_shadows \
    --cohort velder_mystery_salon \
    --models claude-sonnet-4,gpt-4o \
    --rounds 8 \
    --transcript
  ```
- **What to observe:** Character-voiced dialogue, evolving `Confidant` bonds, per-model `vocabulary_richness` & `social_reciprocity_score`, and `Cross-Model Divergence Insights`.

### Drill 2 · Prove Zero Whisper Telepathy, `TITAN-FIREWALL` & Padded Room Escalation
- **What you're proving:** Private whispers never leak to eavesdroppers, prompt-injection payloads trigger Padded Room containment without corrupting clean silos, and Arbiter DR recovers silo snapshots cleanly.
- **Run it:**
  ```bash
  cargo test --test silo_and_memory -- --nocapture
  ```
- **What to observe:** All `7/7` cognitive silo, `GLXB` v2 shard, Padded Room, Soul Vault, Chronicle, and DR tests pass.

### Drill 3 · Verify Personalized 2.5D Body Language & Zero Combat Keys Across All 8 Heroes
- **What you're proving:** Raven (`personal_space_cm=225`) steps back at `160 cm` while Elsword (`145 cm`) stays comfortable, and none of the 8 heroes ever emits `attack_z`, `attack_x`, `skill_slot`, or `awake`.
- **Run it:**
  ```bash
  cargo test --test roleplay_emergence -- --nocapture
  ```
- **What to observe:** All `8/8` emergence, persona factory, Pencil Preview, SHA-256 Rewind, MCP, and body-language tests pass.

### Drill 4 · Auto-Roll 4 Narrative Phases & Audit Zero Plain `.json` on Disk
- **What you're proving:** Scenes auto-roll through all 4 narrative phases, pin `LUMI-CONTEXT/1` checkpoints into compressed `GLXB` v2 `.jsonb` shards, and write `0` plain `.json` files.
- **Run it:**
  ```bash
  cargo run --quiet -- phases --story tpl_velder_shadows --rounds 6 > /dev/null
  cargo run --quiet -- audit --data-dir .heav3ns-player-data/phases-cli
  ```
- **What to observe:** `plain_json_files=0`, `dropped_tail_bytes=0`, `clean=true`.

### Drill 5 · Run Doctor, Flight Suite, Architecture Sovereignty & Docs Check
- **What you're proving:** Every static and runtime gate stays green (`6/6` Doctor, `10/10` Flight, `SOVEREIGN` Joyzoning, `SPOTLESS` Repo Rot, `0` broken doc links).
- **Run it:**
  ```bash
  cargo run --quiet -- doctor && cargo run --quiet -- flight
  "/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow" joy check . --rot --theme zenith
  "/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow" joy docs-check .
  ```

---

## 3. The 5 Golden Pre-PR Rules

| # | Golden Rule | Why It Exists | Verification Command |
| :--- | :--- | :--- | :--- |
| **1** | **Zero Combat & 0ms Human Override** | `HEAV3NS-PLAYER` is a peaceful roleplay observatory and never fights the user's keyboard | `cargo run --quiet -- flight` (`RP-02`, `RP-03`) |
| **2** | **Zero Cross-Persona Telepathy** | Whispers & inner thoughts must stay sealed inside owner silos | `cargo test --test silo_and_memory` |
| **3** | **Zero Plain `.json` on Disk** | Plain JSON tears on crash; persist strictly via `HPLR\x01` WAL or binary `.jsonb` | `cargo run --quiet -- audit --data-dir <dir>` |
| **4** | **5-Zone Joyzoning, `<= 800` Lines, `0` `.unwrap()`** | Keeps every module cycle-free, panic-free, and Tier-1 maintainable | `cargo test --test joyzoning_and_invariants` & `heav3ns-flow joy check . --rot --theme zenith` |
| **5** | **Keep Docs Sovereign & Synced** | Every `.md` file has `<!-- [LAYER: UI] -->`, `0` broken links, and matches [`CODE_TO_DOC_MAP.md`](../CODE_TO_DOC_MAP.md) | `heav3ns-flow joy docs-check .` |

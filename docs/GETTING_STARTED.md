<!-- [LAYER: UI] -->
# Getting Started with HEAV3NS-PLAYER

This guide walks through building, verifying, observing emergent multi-model scenes, wiring Modal **HEAV3NS-FLOW**, and attaching the live **HEAV3NS-CLIENT** CDP browser bridge.

---

## 1. Prerequisites

- **Rust toolchain:** `rustc` / `cargo` `1.80+` (edition 2021)
- **Sibling workspaces present on disk:**
  - `HEAV3NS-CLIENT` (`elsword-client-core` path dependency in [`Cargo.toml`](../Cargo.toml))
  - `HEAV3NS-MICRO` (`heav3ns-micro`, `heav3ns-telemetry`, `meow-joy` path dependencies)
- **Optional (Live Browser Bridge):** Node.js `20+` (zero `npm install` needed — [`bridge/heav3ns-player-bridge.mjs`](../bridge/heav3ns-player-bridge.mjs) uses built-in `fetch` and `WebSocket`)
- **Optional (Live LLM Inference):** A Modal `HEAV3NS-FLOW` endpoint (`meta-models/Muse-Glimmer-1.5-30B-NVFP4`) or local `heav3ns-flow` binary. All local tests, doctor checks, flight suites, and scenes run cleanly offline via the character-voiced fallback synthesizer.

---

## 2. Quick Zero-Key Verification

```bash
# 1. Run all 24 Rust tests across integration, Joyzoning, emergence, RP-room containment, and cognitive silos
cargo test -- --nocapture

# 2. Verify live browser bridge JS syntax
node --check bridge/heav3ns-player-bridge.mjs && node --check bridge/client-telemetry-probe.js

# 3. Run the 6-check Preflight Doctor (PD-01..PD-06)
cargo run --quiet -- doctor

# 4. Run the deterministic 10-scenario Roleplay & Emergence Flight Suite (RP-01..RP-10)
cargo run --quiet -- flight

# 5. Verify native Elsword KNC social wire (SA handshake, EnterVillage, Public/Whisper Chat, UDP pose)
cargo run --quiet -- knc-check

# 6. Audit binary WAL & verify zero plain .json files exist in runtime data dirs
cargo run --quiet -- audit --data-dir .heav3ns-player-data/flight
```

---

## 3. Running Emergent Multi-Model Scenes

```bash
# Readable theater transcript of Velder Mystery Salon with 3 distinct LLM identities:
cargo run --quiet -- scene \
  --story tpl_velder_shadows \
  --cohort velder_mystery_salon \
  --models claude-sonnet-4,gpt-4o \
  --rounds 8 \
  --say "Did anyone count thirteen chimes from the Velder bell tower?" \
  --transcript

# Controlled Model-Mirror Experiment (identical Aisha & Raven DNA under two distinct LLMs):
cargo run --quiet -- scene \
  --story tpl_hamel_fountain \
  --cohort model_mirror_experiment \
  --models claude-sonnet-4 \
  --rounds 8 \
  --transcript

# Auto-roll all 4 Narrative Phases and inspect GLXB v2 shard archive + silo audit:
cargo run --quiet -- phases --story tpl_velder_shadows --rounds 6
cargo run --quiet -- audit --data-dir .heav3ns-player-data/phases-cli

# Populate a live 4-slot RP Room on HEAV3NS-SERVER (strictly RpRoomSlotOnly — no towns, sparring stages, or PvP):
cargo run -- populate-room \
  --server-url http://127.0.0.1:8080 \
  --story tpl_velder_shadows \
  --cohort velder_mystery_salon \
  --models claude-sonnet-4,gpt-4o \
  --rounds 8 \
  --transcript
```

---

## 4. Connecting Modal `HEAV3NS-FLOW` (`Muse-Glimmer-1.5-30B-NVFP4`)

```bash
export HEAV3NS_FLOW_MODAL_URL="https://<workspace>--heav3ns-flow-muse-glimmer-rtx-pro-6000-museglimmersidecar-serve-heav3ns-gateway.modal.run"
export MUSE_GLIMMER_MODEL="meta-models/Muse-Glimmer-1.5-30B-NVFP4"
# Optional credentials if your gateway requires auth:
# export HEAV3NS_FLOW_API_KEY="..."
# export MODAL_PROXY_KEY="..."
# export MODAL_PROXY_SECRET="..."

# Wake sleeping Modal RTX PRO 6000 GPU snapshot & inspect live status:
cargo run -- modal-warmup
cargo run -- modal-status
```

To fail fast without offline persona synthesis during live Modal debugging, pass `--strict-flow` to any CLI subcommand.

---

## 5. Attaching to a Live `HEAV3NS-CLIENT` Browser Session

1. Start `HEAV3NS-CLIENT` web dev server (`http://127.0.0.1:5178`) and launch Chrome/Chromium with remote debugging enabled (`--remote-debugging-port=9222`).
2. Start the `HEAV3NS-PLAYER` Axum control plane:
   ```bash
   cargo run --release -- serve --addr 127.0.0.1:8095 --posture roleplay_active --warmup-modal
   ```
   *(Or pass `--spawn-flow` to spawn a local `heav3ns-flow serve --silo llm` fallback.)*
3. Attach the peaceful Node CDP bridge:
   ```bash
   node bridge/heav3ns-player-bridge.mjs \
     --cdp-port 9222 \
     --player-url http://127.0.0.1:8095 \
     --persona aisha \
     --hz 20 \
     --vision-hz 0.5 \
     --hud
   ```
   Press `Escape` or any keyboard key in the browser tab at any moment to trigger **0ms Human Override**.

---

## 6. Architectural & Documentation Sovereignty Gates

Run the exact `MEOW-JOY` sovereignty checks before committing changes:

```bash
"/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow" joy check . --rot --theme zenith
"/Users/bozoegg/Desktop/HEAV3NS-FLOW/target/debug/heav3ns-flow" joy docs-check .
```

Every commit must preserve:
- **`Status: SOVEREIGN`**, **`Rot Index: 100.0% (SPOTLESS)`**, `0` blocking violations, `0` `SPI-201` cycles, and `0` `SPI-203` Fat Modules (`<= 800` lines per `.rs` file).
- **`0` missing `<!-- [LAYER: UI] -->` headers** and **`0` broken links** across `README.md`, `AGENTS.md`, `ROADMAP.md`, and `docs/**`.
- **`0` `.unwrap()` / `.expect()`** in `src/`, `#![forbid(unsafe_code)]`, and **`0` plain `.json` files** in runtime data directories.

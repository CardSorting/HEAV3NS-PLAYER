<!-- [LAYER: UI] -->
# PB-006: Cross-Model Emergence Experiment Setup & Divergence Analysis

## Purpose
Standardized observatory runbook for running reproducible multi-model roleplay experiments, inspecting readable transcripts, comparing identical personas across different LLM models (`model_mirror_experiment`), and capturing branchable "what-if" rewind timelines.

## Procedure

### 1. Run a Multi-Model Cast Experiment with Theater Transcript
```bash
cargo run --quiet -- scene \
  --story tpl_velder_shadows \
  --cohort velder_mystery_salon \
  --models claude-sonnet-4,gpt-4o \
  --rounds 8 \
  --say "Did anyone else notice the lantern code over Velder's clocktower?" \
  --transcript
```
Inspect the four output sections:
1. **Transcript:** Verify distinct hero voices (`signature_expressions`, `PairwiseBondSeed` hooks, topic callbacks, and Conversational Gravity turn ordering).
2. **Emergent Relationships:** Observe how seeded bonds (e.g., `Aisha -> Raven`, `Aisha -> Eve`) evolve into `Friendly Acquaintance` / `Confidant` / `Kindred Spirit`.
3. **Cross-Model Behavioral Fingerprints:** Compare `avg_novelty_score`, `vocabulary_richness`, `social_reciprocity_score`, `whisper_to_public_ratio`, and `unique_emotions` per model.
4. **Cross-Model Divergence Insights (`model_divergence_notes`):** Review automated spread & behavioral summaries.

### 2. Run a Controlled `model_mirror_experiment` (Same DNA, Different Models)
Isolates pure model-level emergence by placing duplicate Aisha & Raven blueprints side-by-side on Modal `meta-models/Muse-Glimmer-1.5-30B-NVFP4` vs a contrast model:
```bash
cargo run --quiet -- scene \
  --story tpl_hamel_fountain \
  --cohort model_mirror_experiment \
  --models claude-sonnet-4 \
  --rounds 10 \
  --transcript
```

### 3. Branchable "What-If" Time-Machine Experiment (HTTP / MCP)
1. Save a verified atomic `RWND` world+silo checkpoint (`POST /v1/player/rewind`).
2. Inject opening prompt A (e.g., playful rumor) and record the `EmergenceReport`.
3. Restore the exact `snapshot_id` (`POST /v1/player/rewind/restore`) — eliminating all future memory bleed from branch A.
4. Inject opening prompt B (e.g., solemn Velder mystery) and compare how identical models diverge from the exact same tick!

## Verification
- `cargo test --test roleplay_emergence test_rich_cross_model_emergence_fingerprints_and_unique_persona_voices` passes.
- `POST /v1/player/silos/verify` confirms `zero_cross_persona_leakage=true` after every experiment.

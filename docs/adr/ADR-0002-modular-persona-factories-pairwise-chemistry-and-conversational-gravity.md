<!-- [LAYER: UI] -->
# ADR-0002: Modular Persona Factories, Pairwise Chemistry Bonds, Conversational Gravity & Personalized 2.5D Body Language

- **Status**: Accepted (Phases P4, P6)
- **Origin Strategies**: Observatory Mission, Behavioral Emergence Analytics

## Context

Hardcoding character prompts in one monolithic list and rotating speakers with `round % N` produces robotic, interchangeable dialogue where every character stands at the exact same distance and never develops authentic pairwise rapport or observable cross-model divergence.

## Decision

1. **Modular Persona Factory Directory (`src/personas/`):** Separate `PersonaBlueprint`, `BehavioralPriors`, `SpeechRegister`, `PairwiseBondSeed`, `IPersonaFactory`, `PersonaBuilder`, `PersonaFactoryRegistry`, and `CohortFactory` (including `model_mirror_experiment`) from per-hero factory modules (`src/personas/heroes/{elsword,aisha,rena,raven,eve,chung,ara,elesis}.rs`).
2. **Spawn-Time Pairwise Chemistry Seeding:** On `spawn_persona`, [`seed_pairwise_bonds_for_newcomer`](../../src/infrastructure/living_world_analytics.rs) initializes directional `RelationshipEdge` entries from matching `PairwiseBondSeed` hooks, and [`build_persona_system_prompt`](../../src/infrastructure/flow_offline_synthesizer.rs) injects live in-room chemistry into every turn.
3. **Conversational Gravity (`select_next_emergent_speaker`):** Replace rigid round-robin turn order in [`harness_scene_runner.rs`](../../src/core/harness_scene_runner.rs) with [`social_initiative.rs`](../../src/plumbing/social_initiative.rs) scoring direct mentions, whisper pulls, `social_triggers` resonance, pairwise chemistry, `talkativeness`, and anti-monopolization fairness.
4. **Personalized 2.5D Body Language & Rich Divergence Fingerprints:** Drive [`SocialReflexController::decide_with_priors`](../../src/core/social_reflex.rs) using each character's `personal_space_cm` and `wanderlust`, and compute per-model `vocabulary_richness`, `social_reciprocity_score`, `whisper_to_public_ratio`, `model_divergence_notes`, and readable `transcript` (`scene --transcript`).

## Consequences

- **Positive:** Adding new heroes or custom OCs requires zero changes to core orchestration; scenes feel organic, physically expressive, and empirically comparable across LLM models.
- **Trade-off:** `PersonaFactoryRegistry::with_builtin_heroes()` must remain in [`src/personas/mod.rs`](../../src/personas/mod.rs) to prevent an acyclic violation between `factory.rs` and `heroes/mod.rs`.

## Verification

- `cargo test --test roleplay_emergence` (`8/8 PASS`)
- `cargo run --quiet -- scene --story tpl_velder_shadows --cohort velder_mystery_salon --models claude-sonnet-4,gpt-4o --rounds 8 --transcript`

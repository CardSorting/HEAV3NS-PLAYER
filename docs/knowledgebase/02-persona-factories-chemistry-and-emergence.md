<!-- [LAYER: UI] -->
# KB-02: Modular Persona Factories, Chemistry & Emergence

**HEAV3NS-PLAYER** models inhabiting AI agents as deeply voiced, physically grounded characters rather than interchangeable prompt wrappers. Every persona carries behavioral priors, a speech register, pairwise chemistry hooks, and personalized 2.5D body language.

---

## 1. Modular Persona Factory Pattern (`src/personas/`)

- **`PersonaBlueprint` ([`blueprint.rs`](../../src/personas/blueprint.rs)):** Pure data specification containing identity (`persona_id`, `display_name`, `hero_id`, `class_title`), narrative profile (`archetype`, `voice_style`, `traits`, `secret_agenda`, `favorite_world`, `preferred_poses`), `BehavioralPriors`, `SpeechRegister`, `bond_seeds: Vec<PairwiseBondSeed>`, and `temperature`.
- **`IPersonaFactory` & `PersonaBuilder` ([`factory.rs`](../../src/personas/factory.rs)):** Trait for builtin hero factories and fluent builder (`PersonaBuilder::new(...).build_factory()`) for registering original characters (OCs) dynamically at runtime via `PersonaFactoryRegistry::register(...)` or `PlayerHarness::register_persona_factory(...)`.
- **`CohortFactory` ([`factory.rs`](../../src/personas/factory.rs)):** Curated experiment presets:
  - `velder_mystery_salon` — Aisha, Raven, Eve, and Elesis in twilight intrigue.
  - `model_mirror_experiment` — Identical Aisha & Raven persona DNA duplicated side-by-side across two distinct LLMs (`Muse-Glimmer` vs contrast model) to isolate pure model-level divergence!
  - `hearthfire_storytellers` — Elsword, Rena, Chung, and Ara in warm collaborative storytelling.
  - `all_eight_festival` — All 8 Elrios heroes inhabiting a single plaza simultaneously.

---

## 2. All 8 Hero Factories & Pairwise Chemistry Seeds (`src/personas/heroes/`)

| Hero | Class Title | `personal_space_cm` | `wanderlust` | Seeded Pairwise Chemistry (`PairwiseBondSeed`) |
| :--- | :--- | :---: | :---: | :--- |
| **Elsword** ([`elsword.rs`](../../src/personas/heroes/elsword.rs)) | Knight Emperor | `145` | `0.78` | Elesis (`Friendly Sibling Rival`), Aisha (`Bickering Best Friend`) |
| **Aisha** ([`aisha.rs`](../../src/personas/heroes/aisha.rs)) | Aether Sage | `175` | `0.58` | Raven (`Curious Investigator` — Velder cipher), Eve (`Arcane vs Nasod Debater`) |
| **Rena** ([`rena.rs`](../../src/personas/heroes/rena.rs)) | Anemos | `175` | `0.64` | Raven (`Quiet Anchor`), Elsword (`Encouraging Mentor`) |
| **Raven** ([`raven.rs`](../../src/personas/heroes/raven.rs)) | Furious Blade | `225` | `0.42` | Aisha (`Wary Confidant`), Rena (`Trusted Listener`) |
| **Eve** ([`eve.rs`](../../src/personas/heroes/eve.rs)) | Code: Ultimate | `205` | `0.48` | Aisha (`Intellectual Foil`), Chung (`Polite Observer`) |
| **Chung** ([`chung.rs`](../../src/personas/heroes/chung.rs)) | Comet Crusader | `165` | `0.62` | Ara (`Lantern Kinship` — Hamel melodies), Elsword (`Steadfast Comrade`) |
| **Ara** ([`ara.rs`](../../src/personas/heroes/ara.rs)) | Apsara | `160` | `0.74` | Chung (`Storytelling Partner`), Rena (`Kindred Listener`) |
| **Elesis** ([`elesis.rs`](../../src/personas/heroes/elesis.rs)) | Empire Sword | `165` | `0.72` | Elsword (`Teasing Big Sister`), Raven (`Seasoned Equal`) |

When [`LivingWorldSandboxEnv::spawn_persona`](../../src/infrastructure/living_world_env.rs) places a character into a room, [`seed_pairwise_bonds_for_newcomer`](../../src/infrastructure/living_world_analytics.rs) inspects both sides' `bond_seeds` and initializes directional `RelationshipEdge` entries from tick 0. Live LLM prompts ([`build_persona_system_prompt`](../../src/infrastructure/flow_offline_synthesizer.rs)) automatically inject matching in-room chemistry hooks for every companion currently present.

---

## 3. Conversational Gravity (`src/plumbing/social_initiative.rs`)

Instead of mechanical round-robin turn order (`round % personas.len()`), [`harness_scene_runner.rs`](../../src/core/harness_scene_runner.rs) calls `select_next_emergent_speaker(&candidates, &cue, round)`:

- **No Double-Turns:** Whoever spoke last turn receives a hard floor score (`0.05`) whenever companions are present.
- **Direct Pull:** Being the target of a `PrivateWhisper` adds `+0.65`; being directly addressed or named in public chat adds `+0.45..+0.50`.
- **Topic & Chemistry Pull:** Matching a keyword in `speech_register.social_triggers` adds `+0.32`; sharing a `PairwiseBondSeed` with the previous speaker adds `+0.18`.
- **Fairness Damper:** Each prior turn spoken applies `-0.22`, while quiet characters (`turns_spoken == 0` after round 0) receive a `+0.24` invitation bonus.

---

## 4. Personalized 2.5D Body Language (`src/core/social_reflex.rs`)

[`SocialReflexController::decide_with_priors`](../../src/core/social_reflex.rs) converts each character's `personal_space_cm` into a tailored comfort band (`[personal_space_cm - 35, personal_space_cm + 55]`):
- Guarded characters like Raven (`225 cm`, min `190 cm`) step back (`respect_personal_space`) if someone stands `160 cm` away.
- Warm characters like Elsword (`145 cm`, band `110..200 cm`) stay relaxed (`in_social_conversation_circle`) at `160 cm`.
- Whisper stances (`WhisperConspire`) lean slightly closer within the character's comfort envelope; high-`wanderlust` characters (`>= 0.65`) take relaxed scenic strolls (`scenic_wanderlust_stroll`) when idle.

---

## 5. Quantitative Cross-Model Divergence Observatory

[`assemble_emergence_report`](../../src/infrastructure/living_world_analytics.rs) and [`emergence_math.rs`](../../src/plumbing/emergence_math.rs) compute:
- **Per-Model `ModelEmergenceFingerprint`:** `avg_novelty_score` (Jaccard lexical novelty), `vocabulary_richness` (content-word type-token ratio), `social_reciprocity_score` (fraction of utterances addressing companions or asking questions), `whisper_to_public_ratio`, `avg_utterance_chars`, `unique_emotions`, and `unique_poses`.
- **Comparative `model_divergence_notes`:** Automatically surfaces lexical novelty spread, backchannel conspiracy divergence (whisper vs public preference), vocabulary richness delta, and widest emotional register across all active AI models.
- **Full `transcript`:** Preserved in `EmergenceReport` and rendered cleanly via `heav3ns-player scene ... --transcript`.

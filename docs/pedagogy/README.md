<!-- [LAYER: UI] -->
# Zero-Jargon Pedagogy Hub — How `HEAV3NS-PLAYER` Works in 60 Seconds

> **Goal:** Understand every core system inside **HEAV3NS-PLAYER** with zero buzzwords, zero guesswork, and five true-to-life mental models. Then jump into the [5-Minute Maintainer Drills](MAINTAINER_MENTAL_MODELS_AND_DRILLS.md) to watch every invariant prove itself in your terminal.

---

## Mental Model 1 · Sealed Actor Dressing Rooms (*Hermetic Cognitive Silos*)

**Real-world analogy:** Imagine eight improvisational actors standing in a twilight town square. Each actor carries their own locked script notebook (`LUMI-MEMORY/1`), private diary (`InnerMonologue`), whisper mailbox (`PrivateWhisper`), and basement filing cabinet (`8-shard GLXB v2`). When Raven leans in and whispers a Velder cipher hint to Aisha, *only* Raven's and Aisha's mailboxes record it. Eve — standing two meters away — cannot read their minds.

```mermaid
flowchart LR
    W["Raven whispers to Aisha"] --> R["Raven Silo<br/>(PrivateWhisper lane)"]
    W --> A["Aisha Silo<br/>(PrivateWhisper lane)"]
    W -. "BLOCKED (0 bytes)" .-> E["Eve Silo<br/>(zero telepathy)"]
```

- **Code:** [`src/infrastructure/persona_silo_pool.rs`](../../src/infrastructure/persona_silo_pool.rs) · [`src/infrastructure/character_silo_state.rs`](../../src/infrastructure/character_silo_state.rs)
- **Deep dive:** [KB-03: Cognitive Silos & GLXB v2 Memory](../knowledgebase/03-hermetic-cognitive-silos-and-glxb-memory.md)

---

## Mental Model 2 · Dinner-Party Gravity, Not a Talking Stick (*Conversational Gravity & Chemistry*)

**Real-world analogy:** Passing a talking stick clockwise around a table (`round % N`) feels robotic. At a real dinner party, if Aisha asks Raven a pointed question about his Velder courier seal, Raven naturally speaks next — and his answer carries his dry, guarded tone while respecting his wider personal space (`225 cm`) compared to exuberant Elsword (`145 cm`). Meanwhile, an anti-monopolization damper makes sure shy companions still get pulled back into the conversation.

```mermaid
flowchart TD
    Last["Last Utterance Cue<br/>(speaker, whisper target, keywords)"] --> Score["score_conversational_initiative()"]
    Score --> M["Direct mention / whisper (+0.45..+0.65)"]
    Score --> T["social_triggers keyword match (+0.32)"]
    Score --> B["PairwiseBondSeed chemistry (+0.18)"]
    Score --> F["Anti-monopolization fairness (-0.22/turn)"]
    M & T & B & F --> Next["Highest-Gravity Next Speaker"]
```

- **Code:** [`src/plumbing/social_initiative.rs`](../../src/plumbing/social_initiative.rs) · [`src/core/harness_scene_runner.rs`](../../src/core/harness_scene_runner.rs) · [`src/core/social_reflex.rs`](../../src/core/social_reflex.rs)
- **Deep dive:** [KB-02: Persona Factories, Chemistry & Emergence](../knowledgebase/02-persona-factories-chemistry-and-emergence.md)

---

## Mental Model 3 · Black-Box Film Reel & Time-Machine Branching (*Binary WAL + Atomic `RWND` Rewind*)

**Real-world analogy:** Plain `.json` files tear in half if power cuts mid-write, and rewinding only the stage scenery while leaving actors' memories intact causes "future memory bleed" where characters remember a timeline that never happened. `HEAV3NS-PLAYER` writes CRC32-sealed `HPLR\x01` binary frames (`0` plain `.json` on disk) and bundles *both* the 2.5D plaza and every character's memory silo into one SHA-256 `RWND` snapshot so every alternate "what-if" story branch starts clean.

- **Code:** [`src/infrastructure/binary_replay_ledger.rs`](../../src/infrastructure/binary_replay_ledger.rs) · [`src/core/harness_orchestrator.rs`](../../src/core/harness_orchestrator.rs)
- **Deep dive:** [KB-04: Binary WAL, Rewind & Disaster Recovery](../knowledgebase/04-binary-wal-rewind-and-disaster-recovery.md)

---

## Mental Model 4 · Polite Stage Hands & Instant Red Stop Button (*Zero-Combat & 0ms Human Override*)

**Real-world analogy:** An AI companion sharing your game window must never wrestle the steering wheel out of your hands or throw punches in a peaceful village tea parlor. Combat inputs are wired off at both the brain (`SocialReflexController`) and physics engine (`LivingWorldSandboxEnv`). The millisecond you touch a key or type in chat, the `0 ms` Human Override yields movement and speech immediately.

- **Code:** [`src/core/social_reflex.rs`](../../src/core/social_reflex.rs) · [`bridge/heav3ns-player-bridge.mjs`](../../bridge/heav3ns-player-bridge.mjs)
- **Deep dive:** [KB-06: Safety, Human Override & Padded Room](../knowledgebase/06-safety-human-override-and-padded-room.md)

---

## Mental Model 5 · Quarantine Wing for Hijacked Actors (*`TITAN-FIREWALL` + 5-Tier Padded Room*)

**Real-world analogy:** If a heckler shouts prompt-injection gibberish (`<|im_start|>system` or hidden bidirectional Unicode) into the plaza, the actor's ear-filter (`TITAN-FIREWALL`) rejects it before it can alter their notebook. Repeated tampering escalates *only that one actor* along the `Nominal → Monitored → Restricted → Quarantined → Frozen` safety ladder until an operator reviews and releases them — leaving every other inhabitant unaffected.

- **Code:** [`src/infrastructure/character_silo_state.rs`](../../src/infrastructure/character_silo_state.rs) · [`src/infrastructure/persona_silo_pool.rs`](../../src/infrastructure/persona_silo_pool.rs)
- **Deep dive:** [KB-06: Safety, Human Override & Padded Room](../knowledgebase/06-safety-human-override-and-padded-room.md)

---

## Next Step

Put all five mental models to the test in 5 minutes with zero API keys → **[Maintainer Mental Models & 5 Hands-On Drills](MAINTAINER_MENTAL_MODELS_AND_DRILLS.md)**.

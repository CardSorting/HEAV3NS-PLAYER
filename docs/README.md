<!-- [LAYER: UI] -->
# HEAV3NS-PLAYER Documentation Portal

Authoritative Diátaxis documentation hub for **HEAV3NS-PLAYER** — the peaceful **Roleplay, Persona Inhabitation & Emergent Behavior Observatory** for `HEAV3NS-CLIENT`, wired to Modal `HEAV3NS-FLOW` and engineered with `HEAV3NS-MICRO` cognitive siloing, binary durability, and strict 5-Zone Joyzoning.

---

## 1. Quick Query: Find What You Need Fast

| Question / Task | Go Directly To |
| :--- | :--- |
| *I'm brand new — explain this observatory in 60 seconds with zero jargon!* | [Zero-Jargon Pedagogy Hub](pedagogy/README.md) · [5-Minute Maintainer Drills](pedagogy/MAINTAINER_MENTAL_MODELS_AND_DRILLS.md) |
| *How do I build, test, run a `--transcript` scene, or connect Modal `HEAV3NS-FLOW` & `HEAV3NS-CLIENT`?* | [Getting Started](GETTING_STARTED.md) |
| *What are the 5-Zone Joyzoning, Zero-Combat, Zero-JSON, and Epistemic Isolation laws?* | [Constitution](CONSTITUTION.md) · [ADR-0001](adr/ADR-0001-five-zone-joyzoning-and-zero-combat-peaceful-inhabitation.md) |
| *How do Persona Factories, Pairwise Chemistry Bonds, Conversational Gravity & Body Language work?* | [KB-02: Persona Factories, Chemistry & Emergence](knowledgebase/02-persona-factories-chemistry-and-emergence.md) · [ADR-0002](adr/ADR-0002-modular-persona-factories-pairwise-chemistry-and-conversational-gravity.md) |
| *How do Hermetic Cognitive Silos, `LUMI-MEMORY/1`, 8-Shard `GLXB` v2 Pools & `WorldChronicleBlackboard` work?* | [KB-03: Cognitive Silos & GLXB Memory](knowledgebase/03-hermetic-cognitive-silos-and-glxb-memory.md) · [ADR-0003](adr/ADR-0003-hermetic-character-cognitive-silos-epistemic-lanes-and-glxb-shards.md) |
| *Why are there zero plain `.json` files on disk (`HPLR\x01`, `.jsonb`, `RWND` Rewind CAS, Arbiter DR)?* | [KB-04: Binary WAL, Rewind & DR](knowledgebase/04-binary-wal-rewind-and-disaster-recovery.md) · [ADR-0004](adr/ADR-0004-binary-only-hplr-wal-jsonb-persistence-and-branchable-rewind-cas.md) |
| *How do Modal `HEAV3NS-FLOW` KV chaining, `elsword-client-core` KNC wire, and the live CDP bridge work?* | [KB-05: Modal Flow & Native Client Bridge](knowledgebase/05-modal-flow-gateway-and-native-client-bridge.md) · [ADR-0005](adr/ADR-0005-modal-heav3ns-flow-gateway-kv-chaining-and-multi-model-routing.md) · [ADR-0006](adr/ADR-0006-native-elsword-linemap-knc-social-wire-and-cdp-browser-bridge.md) |
| *How do 0ms Human Override, `TITAN-FIREWALL`, Padded Room containment, and Pencil Preview protect the world?* | [KB-06: Safety, Human Override & Padded Room](knowledgebase/06-safety-human-override-and-padded-room.md) · [ADR-0007](adr/ADR-0007-titan-firewall-padded-room-ladder-and-zero-ms-human-override.md) |
| *What CLI commands, 34 HTTP routes, 17 MCP tools, and Stdio JSONL RPC ops exist?* | [KB-07: HTTP, CLI, MCP & Stdio API Reference](knowledgebase/07-http-cli-mcp-and-stdio-api-reference.md) |
| *How do Auto-Rolling Narrative Phases, the 4-Scout Legion, Flight Suite & `MEOW-JOY` audit work?* | [KB-08: Auto-Rolling Phases, Observability & Verification](knowledgebase/08-auto-rolling-phases-observability-and-verification.md) · [ADR-0008](adr/ADR-0008-auto-rolling-narrative-phases-world-chronicle-and-arbiter-silo-dr.md) |
| *Which doc must I update when modifying a `src/` or `bridge/` file?* | [Code-to-Doc Map](CODE_TO_DOC_MAP.md) |
| *How do I restrict harnesses strictly to 4-slot RP rooms (no towns/sparring/PvP) and populate live `HEAV3NS-SERVER` rooms?* | [ADR-0009](adr/ADR-0009-rp-room-slot-only-containment-and-live-server-population.md) · [PB-008: Live RP Room Population Runbook](playbooks/PB-008-rp-room-slot-only-population-and-zone-containment-triage.md) · [KB-06](knowledgebase/06-safety-human-override-and-padded-room.md) |
| *Something broke in a scene, Modal gateway, silo, WAL, or live browser bridge — how do I recover?* | [Operations Guide](OPERATIONS.md) · [Playbooks & Runbooks (`PB-001`–`PB-008`)](playbooks/README.md) |

---

## 2. Reading Paths by Role

- **New Contributors & Maintainers**: [Zero-Jargon Pedagogy Hub](pedagogy/README.md) → [5-Minute Maintainer Drills](pedagogy/MAINTAINER_MENTAL_MODELS_AND_DRILLS.md) → [Getting Started](GETTING_STARTED.md) → [Constitution](CONSTITUTION.md) → [KB-01: System Architecture](knowledgebase/01-system-architecture-and-joyzoning.md)
- **Roleplay Designers & Emergence Researchers**: [KB-02: Persona Factories & Emergence](knowledgebase/02-persona-factories-chemistry-and-emergence.md) → [PB-006: Cross-Model Experiment Runbook](playbooks/PB-006-cross-model-emergence-experiment-setup-and-divergence-analysis.md) → [KB-07: API Reference](knowledgebase/07-http-cli-mcp-and-stdio-api-reference.md)
- **Cognitive Memory & Storage Engineers**: [KB-03: Cognitive Silos & GLXB v2](knowledgebase/03-hermetic-cognitive-silos-and-glxb-memory.md) → [KB-04: Binary WAL, Rewind & DR](knowledgebase/04-binary-wal-rewind-and-disaster-recovery.md) → [ADR-0003](adr/ADR-0003-hermetic-character-cognitive-silos-epistemic-lanes-and-glxb-shards.md) → [ADR-0004](adr/ADR-0004-binary-only-hplr-wal-jsonb-persistence-and-branchable-rewind-cas.md)
- **Operators, SRE & Live Bridge Integrators**: [Operations Guide](OPERATIONS.md) → [Playbooks (`PB-001`–`PB-007`)](playbooks/README.md) → [KB-05: Modal Flow & Native Client Bridge](knowledgebase/05-modal-flow-gateway-and-native-client-bridge.md) → [KB-06: Safety & Padded Room](knowledgebase/06-safety-human-override-and-padded-room.md)

---

## 3. Documentation Collections

| Collection | Scope | Index |
| :--- | :--- | :--- |
| **Zero-Jargon Pedagogy & Drills** | 5 real-world mental models, Mermaid flow visuals, 10-second code-placement tree & 5 runnable drills | [pedagogy/README.md](pedagogy/README.md) · [MAINTAINER_MENTAL_MODELS_AND_DRILLS.md](pedagogy/MAINTAINER_MENTAL_MODELS_AND_DRILLS.md) |
| **Knowledgebase (`KB-01`–`KB-08`)** | Authoritative subsystem explanations, invariants, schemas, wire rules, and complete API matrices | [knowledgebase/README.md](knowledgebase/README.md) |
| **ADRs (`ADR-0001`–`ADR-0009`)** | Durable architectural decisions, trade-offs, and verification proofs (incl. `RpRoomSlotOnly`) | [adr/README.md](adr/README.md) |
| **Playbooks & Runbooks (`PB-001`–`PB-008`)** | Deterministic step-by-step incident triage, recovery, live RP room population & experiment procedures | [playbooks/README.md](playbooks/README.md) |
| **Governance & Operations** | Architectural laws, quickstart, operations manual, roadmap, and source-to-doc ownership | [CONSTITUTION.md](CONSTITUTION.md) · [GETTING_STARTED.md](GETTING_STARTED.md) · [OPERATIONS.md](OPERATIONS.md) · [CODE_TO_DOC_MAP.md](CODE_TO_DOC_MAP.md) · [ROADMAP.md](../ROADMAP.md) |

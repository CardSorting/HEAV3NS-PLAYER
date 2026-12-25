// [LAYER: CORE]
//! Auto-Rolling Narrative Phases & Milestones Engine (`G51`–`G58` parity with `HEAV3NS-MICRO`
//! `AutopilotOrchestrator` / `ProjectPhasePlan`; 0% I/O, 0 `.unwrap()`).
//!
//! Guides multi-persona emergent roleplay arcs through structured, verifiable acts with:
//!   - Ordered milestones (`Pending → InProgress → Completed | Failed | Skipped`)
//!   - Bounded pass counters (`pass_number / max_passes`) for remediation retries
//!   - Automatic `LUMI-CONTEXT/1` checkpoint pinning into every participating persona's `GLXB` v2 shard pool.

use crate::domain::errors::PlayerError;
use crate::domain::interfaces::{INarrativePhaseStore, IPersonaSiloPool};
use crate::domain::narrative_phase_types::{
    NarrativeMilestone, NarrativeMilestoneStatus, NarrativePhase, NarrativePhasePlan,
    NarrativePhaseRollOutcome, NarrativePhaseStatus, DEFAULT_NARRATIVE_PHASE_BUDGET_TOKENS,
    MAX_MILESTONES_PER_NARRATIVE_PHASE, MAX_NARRATIVE_PHASES,
};
use crate::plumbing::crc32::now_ms;
use std::sync::Arc;

/// Specification for creating a custom narrative phase via HTTP, CLI, or MCP.
#[derive(Debug, Clone)]
pub struct CustomNarrativePhaseSpec {
    pub id: String,
    pub title: String,
    pub objective: String,
    pub exit_gate_criteria: String,
    pub max_passes: u32,
    pub milestones: Vec<String>,
}

pub struct NarrativePhaseEngine {
    plan: NarrativePhasePlan,
    store: Option<Arc<dyn INarrativePhaseStore>>,
}

impl NarrativePhaseEngine {
    pub fn load_or_default(
        store: Option<Arc<dyn INarrativePhaseStore>>,
        session_id: &str,
        story_title: &str,
    ) -> Self {
        if let Some(ref st) = store {
            if let Some(existing) = st.load_plan() {
                return Self {
                    plan: existing,
                    store,
                };
            }
        }
        let mut engine = Self::default_sovereign_arc(session_id, story_title);
        engine.store = store;
        engine.persist();
        engine
    }

    pub fn reset_arc(&mut self, session_id: &str, story_title: &str) {
        let fresh = Self::default_sovereign_arc(session_id, story_title);
        self.plan = fresh.plan;
        self.persist();
    }

    fn persist(&self) {
        if let Some(ref st) = self.store {
            let _ = st.save_plan(&self.plan);
        }
    }

    /// Charges context token usage against the active phase's budget (`G54`), returning
    /// `(allocated_tokens, budget_tokens, exceeded)`.
    pub fn record_context_allocation(&mut self, tokens: usize) -> (usize, usize, bool) {
        let now = now_ms();
        if let Some(active) = self.plan.active_phase_mut() {
            active.allocated_context_tokens =
                active.allocated_context_tokens.saturating_add(tokens);
            active.updated_at_ms = now;
            let alloc = active.allocated_context_tokens;
            let budget = active.context_budget_tokens;
            self.plan.updated_at_ms = now;
            self.persist();
            return (alloc, budget, alloc > budget);
        }
        (0, DEFAULT_NARRATIVE_PHASE_BUDGET_TOKENS, false)
    }

    pub fn default_sovereign_arc(session_id: &str, story_title: &str) -> Self {
        let now = now_ms();
        let phases = vec![
            NarrativePhase {
                id: "phase-1".to_string(),
                index: 1,
                title: "Phase 1 · Arrival, Atmosphere & Persona Grounding".to_string(),
                objective: "Establish scene atmosphere, natural 2.5D spacing, and initial in-character greetings.".to_string(),
                exit_gate_criteria: "All personas grounded in silos and opening public dialogue exchanged.".to_string(),
                status: NarrativePhaseStatus::Active,
                pass_number: 1,
                max_passes: 3,
                context_budget_tokens: DEFAULT_NARRATIVE_PHASE_BUDGET_TOKENS,
                allocated_context_tokens: 0,
                milestones: vec![
                    NarrativeMilestone {
                        id: "M1.1".to_string(),
                        title: "Seed Hermetic Per-Persona Cognitive Silos".to_string(),
                        status: NarrativeMilestoneStatus::Pending,
                        owner_persona_id: None,
                        evidence: Vec::new(),
                        updated_at_ms: now,
                    },
                    NarrativeMilestone {
                        id: "M1.2".to_string(),
                        title: "Establish Opening Town Banter & Emotes".to_string(),
                        status: NarrativeMilestoneStatus::Pending,
                        owner_persona_id: None,
                        evidence: Vec::new(),
                        updated_at_ms: now,
                    },
                ],
                gate_evidence: Vec::new(),
                updated_at_ms: now,
            },
            NarrativePhase {
                id: "phase-2".to_string(),
                index: 2,
                title: "Phase 2 · Secrets, Whispers & Relationship Threads".to_string(),
                objective: "Surface personal agendas, private `/w` backchannels, and subjective relationship shifts.".to_string(),
                exit_gate_criteria: "Relationship edges active and epistemic whisper boundaries intact.".to_string(),
                status: NarrativePhaseStatus::Pending,
                pass_number: 0,
                max_passes: 3,
                context_budget_tokens: DEFAULT_NARRATIVE_PHASE_BUDGET_TOKENS,
                allocated_context_tokens: 0,
                milestones: vec![
                    NarrativeMilestone {
                        id: "M2.1".to_string(),
                        title: "Private Whisper or Agenda Revelation".to_string(),
                        status: NarrativeMilestoneStatus::Pending,
                        owner_persona_id: None,
                        evidence: Vec::new(),
                        updated_at_ms: now,
                    },
                    NarrativeMilestone {
                        id: "M2.2".to_string(),
                        title: "Subjective Relationship Impression Recorded".to_string(),
                        status: NarrativeMilestoneStatus::Pending,
                        owner_persona_id: None,
                        evidence: Vec::new(),
                        updated_at_ms: now,
                    },
                ],
                gate_evidence: Vec::new(),
                updated_at_ms: now,
            },
            NarrativePhase {
                id: "phase-3".to_string(),
                index: 3,
                title: "Phase 3 · Fate Twist, Branching Choice & GLXB Archival".to_string(),
                objective: "Spark tabletop d20 fate rolls or story branch choices and checkpoint memories to GLXB v2 shards.".to_string(),
                exit_gate_criteria: "Narrative turn pivoted and rolled checkpoint pinned in character GLXB shards.".to_string(),
                status: NarrativePhaseStatus::Pending,
                pass_number: 0,
                max_passes: 3,
                context_budget_tokens: DEFAULT_NARRATIVE_PHASE_BUDGET_TOKENS,
                allocated_context_tokens: 0,
                milestones: vec![
                    NarrativeMilestone {
                        id: "M3.1".to_string(),
                        title: "Fate Dice Roll or Story Choice Branch".to_string(),
                        status: NarrativeMilestoneStatus::Pending,
                        owner_persona_id: None,
                        evidence: Vec::new(),
                        updated_at_ms: now,
                    },
                    NarrativeMilestone {
                        id: "M3.2".to_string(),
                        title: "Pin Rolled LUMI-CONTEXT/1 Checkpoint in GLXB Shards".to_string(),
                        status: NarrativeMilestoneStatus::Pending,
                        owner_persona_id: None,
                        evidence: Vec::new(),
                        updated_at_ms: now,
                    },
                ],
                gate_evidence: Vec::new(),
                updated_at_ms: now,
            },
            NarrativePhase {
                id: "phase-4".to_string(),
                index: 4,
                title: "Phase 4 · Chronicle Closeout & Silo Isolation Proof".to_string(),
                objective: "Consolidate emergent takeaways and certify zero cross-persona leakage across all SHA-256 chains.".to_string(),
                exit_gate_criteria: "All SHA-256 silo chains verified, GLXB shards intact, and emergence chronicle sealed.".to_string(),
                status: NarrativePhaseStatus::Pending,
                pass_number: 0,
                max_passes: 3,
                context_budget_tokens: DEFAULT_NARRATIVE_PHASE_BUDGET_TOKENS,
                allocated_context_tokens: 0,
                milestones: vec![
                    NarrativeMilestone {
                        id: "M4.1".to_string(),
                        title: "Verify SHA-256 Silo Chains & Zero Leakage".to_string(),
                        status: NarrativeMilestoneStatus::Pending,
                        owner_persona_id: None,
                        evidence: Vec::new(),
                        updated_at_ms: now,
                    },
                    NarrativeMilestone {
                        id: "M4.2".to_string(),
                        title: "Seal Multi-Model Emergence Report".to_string(),
                        status: NarrativeMilestoneStatus::Pending,
                        owner_persona_id: None,
                        evidence: Vec::new(),
                        updated_at_ms: now,
                    },
                ],
                gate_evidence: Vec::new(),
                updated_at_ms: now,
            },
        ];

        Self {
            plan: NarrativePhasePlan {
                plan_id: format!("nplan-{session_id}-{now}"),
                session_id: session_id.to_string(),
                story_title: story_title.to_string(),
                auto_roll_enabled: true,
                total_rolls: 0,
                context_ledger_checkpoints: Vec::new(),
                phases,
                created_at_ms: now,
                updated_at_ms: now,
            },
            store: None,
        }
    }

    pub fn plan(&self) -> &NarrativePhasePlan {
        &self.plan
    }

    pub fn active_phase_anchor(&self) -> String {
        self.plan.format_active_phase_anchor()
    }

    pub fn replace_plan(
        &mut self,
        session_id: &str,
        story_title: &str,
        specs: Vec<CustomNarrativePhaseSpec>,
        auto_roll_enabled: bool,
    ) -> Result<NarrativePhasePlan, PlayerError> {
        if specs.is_empty() {
            return Err(PlayerError::Validation(
                "Narrative phase plan requires at least one phase".into(),
            ));
        }
        let now = now_ms();
        let mut phases = Vec::new();
        for (idx, s) in specs.into_iter().take(MAX_NARRATIVE_PHASES).enumerate() {
            let p_idx = idx + 1;
            let pid = if s.id.trim().is_empty() {
                format!("phase-{p_idx}")
            } else {
                s.id.trim().to_string()
            };
            let mut milestones: Vec<NarrativeMilestone> = s
                .milestones
                .into_iter()
                .take(MAX_MILESTONES_PER_NARRATIVE_PHASE)
                .enumerate()
                .filter(|(_, m)| !m.trim().is_empty())
                .map(|(mi, title)| NarrativeMilestone {
                    id: format!("M{p_idx}.{}", mi + 1),
                    title: title.trim().to_string(),
                    status: NarrativeMilestoneStatus::Pending,
                    owner_persona_id: None,
                    evidence: Vec::new(),
                    updated_at_ms: now,
                })
                .collect();
            if milestones.is_empty() {
                milestones.push(NarrativeMilestone {
                    id: format!("M{p_idx}.1"),
                    title: format!("Deliver {}", s.title),
                    status: NarrativeMilestoneStatus::Pending,
                    owner_persona_id: None,
                    evidence: Vec::new(),
                    updated_at_ms: now,
                });
            }
            let is_first = phases.is_empty();
            phases.push(NarrativePhase {
                id: pid,
                index: p_idx,
                title: s.title,
                objective: s.objective,
                exit_gate_criteria: s.exit_gate_criteria,
                status: if is_first {
                    NarrativePhaseStatus::Active
                } else {
                    NarrativePhaseStatus::Pending
                },
                pass_number: if is_first { 1 } else { 0 },
                max_passes: s.max_passes.clamp(1, 5),
                context_budget_tokens: DEFAULT_NARRATIVE_PHASE_BUDGET_TOKENS,
                allocated_context_tokens: 0,
                milestones,
                gate_evidence: Vec::new(),
                updated_at_ms: now,
            });
        }
        self.plan = NarrativePhasePlan {
            plan_id: format!("nplan-{session_id}-{now}"),
            session_id: session_id.to_string(),
            story_title: story_title.to_string(),
            auto_roll_enabled,
            total_rolls: 0,
            context_ledger_checkpoints: Vec::new(),
            phases,
            created_at_ms: now,
            updated_at_ms: now,
        };
        self.persist();
        Ok(self.plan.clone())
    }

    pub fn update_milestone(
        &mut self,
        phase_id: &str,
        milestone_id: &str,
        status: NarrativeMilestoneStatus,
        owner_persona_id: Option<&str>,
        evidence: Option<&str>,
    ) -> Result<(), PlayerError> {
        let now = now_ms();
        let phase = self
            .plan
            .phases
            .iter_mut()
            .find(|p| p.id == phase_id)
            .ok_or_else(|| PlayerError::Validation(format!("Unknown phase '{phase_id}'")))?;
        let ms = phase
            .milestones
            .iter_mut()
            .find(|m| m.id == milestone_id)
            .ok_or_else(|| {
                PlayerError::Validation(format!(
                    "Unknown milestone '{milestone_id}' in phase '{phase_id}'"
                ))
            })?;
        ms.status = status;
        if let Some(owner) = owner_persona_id {
            ms.owner_persona_id = Some(owner.to_string());
        }
        if let Some(ev) = evidence {
            if !ev.trim().is_empty() {
                ms.evidence.push(ev.trim().to_string());
            }
        }
        ms.updated_at_ms = now;
        phase.updated_at_ms = now;
        self.plan.updated_at_ms = now;
        self.persist();
        Ok(())
    }

    /// Evaluates the active phase's exit gate and auto-rolls to the next phase (or a bounded
    /// remediation pass if the gate failed), pinning a `LUMI-CONTEXT/1` checkpoint into every
    /// participating persona's `GLXB` v2 compressed shard pool!
    pub fn verify_and_roll_active_phase(
        &mut self,
        gate_passed: bool,
        evidence_note: &str,
        silos: &dyn IPersonaSiloPool,
        persona_ids: &[String],
        tick: u64,
    ) -> NarrativePhaseRollOutcome {
        let now = now_ms();
        let Some(active_idx) = self
            .plan
            .phases
            .iter()
            .position(|p| p.status == NarrativePhaseStatus::Active)
        else {
            return NarrativePhaseRollOutcome::NoActivePhase;
        };

        let phase_id = self.plan.phases[active_idx].id.clone();
        if !evidence_note.trim().is_empty() {
            self.plan.phases[active_idx]
                .gate_evidence
                .push(evidence_note.trim().to_string());
        }

        if gate_passed {
            // Mark any remaining pending milestones satisfied upon verified gate pass
            for ms in &mut self.plan.phases[active_idx].milestones {
                if !ms.status.is_satisfied() {
                    ms.status = NarrativeMilestoneStatus::Completed;
                    ms.updated_at_ms = now;
                }
            }
            self.plan.phases[active_idx].status = NarrativePhaseStatus::Passed;
            self.plan.phases[active_idx].updated_at_ms = now;
            self.plan.total_rolls = self.plan.total_rolls.saturating_add(1);

            let ckpt_id = format!("nckpt:{}:{}:t{tick}", self.plan.session_id, phase_id);
            self.plan.context_ledger_checkpoints.push(ckpt_id.clone());
            let ckpt_summary = format!(
                "Passed {} ({}) | evidence={} | milestones={}/{}",
                phase_id,
                self.plan.phases[active_idx].title,
                evidence_note,
                self.plan.phases[active_idx].completed_milestones(),
                self.plan.phases[active_idx].milestones.len()
            );
            for pid in persona_ids {
                silos.ingest_phase_checkpoint(pid, &phase_id, &ckpt_id, &ckpt_summary, tick);
            }

            // Activate next pending phase if auto-roll is enabled
            if self.plan.auto_roll_enabled {
                if let Some(next) = self
                    .plan
                    .phases
                    .iter_mut()
                    .skip(active_idx + 1)
                    .find(|p| p.status == NarrativePhaseStatus::Pending)
                {
                    next.status = NarrativePhaseStatus::Active;
                    next.pass_number = next.pass_number.max(1);
                    next.updated_at_ms = now;
                    let next_id = next.id.clone();
                    self.plan.updated_at_ms = now;
                    self.persist();
                    return NarrativePhaseRollOutcome::AdvancedToNextPhase {
                        completed_phase_id: phase_id,
                        next_phase_id: next_id,
                        checkpoint_id: ckpt_id,
                    };
                }
            }

            self.plan.updated_at_ms = now;
            self.persist();
            NarrativePhaseRollOutcome::AllPhasesCompleted {
                total_phases: self.plan.phases.len(),
                total_rolls: self.plan.total_rolls,
                final_checkpoint_id: ckpt_id,
            }
        } else {
            let phase = &mut self.plan.phases[active_idx];
            if phase.pass_number < phase.max_passes {
                phase.pass_number = phase.pass_number.saturating_add(1);
                phase.updated_at_ms = now;
                self.plan.total_rolls = self.plan.total_rolls.saturating_add(1);
                self.plan.updated_at_ms = now;
                let next_pass = phase.pass_number;
                let max_p = phase.max_passes;
                self.persist();
                NarrativePhaseRollOutcome::RolledRemediationPass {
                    phase_id,
                    next_pass_number: next_pass,
                    max_passes: max_p,
                }
            } else {
                phase.status = NarrativePhaseStatus::Failed;
                phase.updated_at_ms = now;
                self.plan.updated_at_ms = now;
                let max_p = phase.max_passes;
                self.persist();
                NarrativePhaseRollOutcome::ExhaustedPasses {
                    phase_id,
                    max_passes: max_p,
                }
            }
        }
    }
}

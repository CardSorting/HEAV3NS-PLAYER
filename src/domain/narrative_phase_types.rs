// [LAYER: DOMAIN]
//! Pure Domain State Machine for Auto-Rolling Narrative Phases & Milestones (`G51`–`G58` parity
//! from `HEAV3NS-MICRO` `ProjectPhasePlan` / `AutoRollPlan`, 0% I/O, 0 `.unwrap()`).

use serde::{Deserialize, Serialize};

pub const MAX_NARRATIVE_PHASES: usize = 8;
pub const MAX_MILESTONES_PER_NARRATIVE_PHASE: usize = 8;
pub const DEFAULT_NARRATIVE_PHASE_BUDGET_TOKENS: usize = 16_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NarrativePhaseStatus {
    #[default]
    Pending,
    Active,
    Verifying,
    Passed,
    Failed,
    Skipped,
}

impl NarrativePhaseStatus {
    pub const fn is_terminal(self) -> bool {
        matches!(self, Self::Passed | Self::Failed | Self::Skipped)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum NarrativeMilestoneStatus {
    #[default]
    Pending,
    InProgress,
    Completed,
    Failed,
    Skipped,
}

impl NarrativeMilestoneStatus {
    pub const fn is_satisfied(self) -> bool {
        matches!(self, Self::Completed | Self::Skipped)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NarrativePhaseRollOutcome {
    AdvancedToNextPhase {
        completed_phase_id: String,
        next_phase_id: String,
        checkpoint_id: String,
    },
    RolledRemediationPass {
        phase_id: String,
        next_pass_number: u32,
        max_passes: u32,
    },
    ExhaustedPasses {
        phase_id: String,
        max_passes: u32,
    },
    AllPhasesCompleted {
        total_phases: usize,
        total_rolls: u32,
        final_checkpoint_id: String,
    },
    NoActivePhase,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NarrativeMilestone {
    pub id: String,
    pub title: String,
    pub status: NarrativeMilestoneStatus,
    #[serde(default)]
    pub owner_persona_id: Option<String>,
    #[serde(default)]
    pub evidence: Vec<String>,
    pub updated_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NarrativePhase {
    pub id: String,
    pub index: usize,
    pub title: String,
    pub objective: String,
    pub exit_gate_criteria: String,
    pub status: NarrativePhaseStatus,
    pub pass_number: u32,
    pub max_passes: u32,
    pub context_budget_tokens: usize,
    pub allocated_context_tokens: usize,
    pub milestones: Vec<NarrativeMilestone>,
    pub gate_evidence: Vec<String>,
    pub updated_at_ms: u64,
}

impl NarrativePhase {
    pub fn completed_milestones(&self) -> usize {
        self.milestones
            .iter()
            .filter(|m| m.status.is_satisfied())
            .count()
    }

    pub fn all_milestones_satisfied(&self) -> bool {
        !self.milestones.is_empty() && self.milestones.iter().all(|m| m.status.is_satisfied())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NarrativePhasePlan {
    pub plan_id: String,
    pub session_id: String,
    pub story_title: String,
    pub auto_roll_enabled: bool,
    pub total_rolls: u32,
    pub context_ledger_checkpoints: Vec<String>,
    pub phases: Vec<NarrativePhase>,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
}

impl NarrativePhasePlan {
    /// Returns the currently active narrative phase, if any.
    pub fn active_phase(&self) -> Option<&NarrativePhase> {
        self.phases
            .iter()
            .find(|p| p.status == NarrativePhaseStatus::Active)
    }

    pub fn active_phase_mut(&mut self) -> Option<&mut NarrativePhase> {
        self.phases
            .iter_mut()
            .find(|p| p.status == NarrativePhaseStatus::Active)
    }

    /// Formats a compact, KV-cache-stable immutable phase anchor banner injected into
    /// each persona's prompt (`engine_compaction_ops.rs` scope-anchor parity).
    pub fn format_active_phase_anchor(&self) -> String {
        match self.active_phase() {
            Some(p) => {
                let done = p.completed_milestones();
                let total = p.milestones.len();
                let next_m = p
                    .milestones
                    .iter()
                    .find(|m| !m.status.is_satisfied())
                    .map(|m| format!("{}:{}", m.id, m.title))
                    .unwrap_or_else(|| "exit-gate-ready".to_string());
                format!(
                    "[NARRATIVE PHASE ANCHOR | {} ({}/{}) | pass {}/{} | milestones {}/{} | next={}] {}",
                    p.id,
                    p.index,
                    self.phases.len(),
                    p.pass_number,
                    p.max_passes,
                    done,
                    total,
                    next_m,
                    p.objective
                )
            }
            None => format!(
                "[NARRATIVE PHASE ANCHOR | COMPLETE | story='{}' | rolls={}]",
                self.story_title, self.total_rolls
            ),
        }
    }
}

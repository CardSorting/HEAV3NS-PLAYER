// [LAYER: CORE]
//! Outcome-Aware, Stale-`som_id`-Safe Social CUA Batch Settlement (`HEAV3NS-MICRO`
//! `cua_batch_operation` + `cua_unified_orchestrator` methodology, 0% I/O).

use crate::domain::action_types::SpatialUiRequest;
use crate::domain::native_types::{CuaBatchStep, StateDeltaProof};
use crate::domain::observation_types::WorldObservation;
use crate::plumbing::crc32::sha256_str;

pub fn canonical_target_key(obs: &WorldObservation, req: &SpatialUiRequest) -> String {
    if let Some(ref tid) = req.target_id {
        let norm = tid.trim().to_ascii_lowercase();
        if !norm.is_empty() {
            return format!("el:{norm}");
        }
    }
    if let Some(sid) = req.som_id {
        if let Some(el) = obs.hud_elements.iter().find(|h| h.som_id == sid) {
            return format!("el:{}", el.id.to_ascii_lowercase());
        }
        return format!("som:{sid}");
    }
    format!("act:{}", req.action.to_ascii_lowercase())
}

pub fn is_raw_som_id_only(step: &CuaBatchStep) -> bool {
    step.request.som_id.is_some_and(|s| s > 0)
        && step
            .request
            .target_id
            .as_deref()
            .map(|s| s.trim().is_empty())
            .unwrap_or(true)
}

pub fn observation_ui_digest(obs: &WorldObservation) -> String {
    let hud_sig: String = obs
        .hud_elements
        .iter()
        .map(|h| format!("{}:{}:{}", h.id, h.enabled, h.focused))
        .collect::<Vec<_>>()
        .join(",");
    sha256_str(&format!(
        "ui:v1|world={}|mood={}|modal={:?}|hud=[{}]",
        obs.world_key,
        obs.room_mood.as_str(),
        obs.active_modal,
        hud_sig
    ))
}

pub fn compute_state_delta_proof(
    before: &WorldObservation,
    after: &WorldObservation,
    verdict_confirmed: bool,
) -> StateDeltaProof {
    let before_digest = observation_ui_digest(before);
    let after_digest = observation_ui_digest(after);
    let modal_transitioned = before.active_modal != after.active_modal;
    let world_changed = before.world_key != after.world_key || before.room_mood != after.room_mood;
    let mut signals = Vec::new();
    if world_changed {
        signals.push("world_or_mood_changed".to_string());
    }
    if modal_transitioned {
        signals.push("dialog_changed".to_string());
    }
    if before_digest != after_digest {
        signals.push("ui_digest_changed".to_string());
    }
    if verdict_confirmed {
        signals.push("micro_wrapper_b_confirmed".to_string());
    }
    let som_ids_invalidated = modal_transitioned || world_changed;
    let state_changed =
        before_digest != after_digest || modal_transitioned || world_changed || verdict_confirmed;

    StateDeltaProof {
        before_digest,
        after_digest,
        state_changed,
        modal_transitioned,
        som_ids_invalidated,
        signals,
    }
}

#[derive(Debug, Default)]
pub struct BatchSettlementTracker {
    pub useful_steps: usize,
    pub neutral_steps: usize,
    pub wasteful_steps: usize,
    pub verified_transitions: usize,
    pub som_ids_invalidated: bool,
    pub no_op_streak: u32,
}

impl BatchSettlementTracker {
    pub fn record_step(
        &mut self,
        idx: usize,
        proof: &StateDeltaProof,
        stop_on_noop: bool,
    ) -> (String, Option<String>) {
        if proof.som_ids_invalidated {
            self.som_ids_invalidated = true;
        }
        if proof.state_changed {
            self.useful_steps += 1;
            self.verified_transitions += 1;
            self.no_op_streak = 0;
            ("useful".to_string(), None)
        } else {
            self.wasteful_steps += 1;
            self.no_op_streak += 1;
            let halt = if self.no_op_streak >= 2 {
                Some(format!(
                    "CUA_BATCH_STUCK_GUARD_HALT: step {idx} reached noOpStreak={}",
                    self.no_op_streak
                ))
            } else if stop_on_noop {
                Some(format!(
                    "CUA_BATCH_NOOP_HALT: step {idx} verified zero UI state change"
                ))
            } else {
                None
            };
            ("wasteful".to_string(), halt)
        }
    }
}

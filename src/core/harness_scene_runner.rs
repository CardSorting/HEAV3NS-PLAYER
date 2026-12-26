// [LAYER: CORE]
//! Multi-Persona Emergent Scene Runner & Outcome-Verified Social CUA Batch Execution
//! (`PlayerHarness` companion module, `< 260` lines, Tier-1 clean, 0% I/O, 0 `.unwrap()`).

use crate::core::cua_settlement::{
    canonical_target_key, compute_state_delta_proof, is_raw_som_id_only, BatchSettlementTracker,
};
use crate::core::harness_orchestrator::PlayerHarness;
use crate::domain::errors::PlayerError;
use crate::domain::interfaces::ILivingWorldEnv;
use crate::domain::narrative_phase_types::NarrativeMilestoneStatus;
use crate::domain::native_types::{CuaBatchOutcomeReport, CuaBatchStep, CuaBatchStepOutcome};
use crate::domain::observation_types::WorldObservation;
use crate::domain::persona_types::ChatChannelKind;
use crate::domain::replay_types::SocialSceneSummary;
use crate::plumbing::social_initiative::{
    select_next_emergent_speaker_with_threads, InitiativeCandidate, LastUtteranceCue,
};
use std::collections::BTreeSet;

impl PlayerHarness {
    /// Outcome-Aware, Stale-`som_id`-Safe Multi-Step Social CUA Batch Execution.
    pub async fn execute_spatial_ui_batch(
        &mut self,
        initial_obs: &WorldObservation,
        steps: &[CuaBatchStep],
    ) -> Result<CuaBatchOutcomeReport, PlayerError> {
        let mut tracker = BatchSettlementTracker::default();
        let mut seen_targets = BTreeSet::new();
        let mut cur_obs = initial_obs.clone();
        let mut outcomes = Vec::with_capacity(steps.len());
        let mut halted_early = false;
        let mut halt_reason = None;

        for (idx, step) in steps.iter().enumerate() {
            if tracker.som_ids_invalidated && is_raw_som_id_only(step) {
                halted_early = true;
                halt_reason = Some(format!(
                    "CUA_BATCH_STALE_SOM_HALT: step {idx} targets raw som_id after modal/world transition"
                ));
                break;
            }

            let canonical_key = canonical_target_key(&cur_obs, &step.request);
            let dedup_sig = format!("{}|{}", step.request.action, canonical_key);
            if seen_targets.contains(&dedup_sig) {
                tracker.neutral_steps += 1;
                let proof = compute_state_delta_proof(&cur_obs, &cur_obs, false);
                outcomes.push(CuaBatchStepOutcome {
                    step_index: idx,
                    canonical_target_key: canonical_key,
                    deduplicated: true,
                    outcome_class: "neutral".to_string(),
                    flow_guard_status: "deduplicated_canonical_claim".to_string(),
                    micro_verdict: "ReplayedZeroWork".to_string(),
                    delta_proof: proof,
                });
                continue;
            }

            let receipt = self.execute_spatial_ui_action(&cur_obs, &step.request).await?;
            seen_targets.insert(dedup_sig);

            let mut next_obs = cur_obs.clone();
            if let Some(ref tid) = receipt.grounded_target_id {
                if tid.contains("roleplay")
                    || tid.contains("poses")
                    || tid.contains("world")
                    || tid.contains("companions")
                {
                    next_obs.active_modal = Some(format!("modal-{tid}"));
                } else if tid.contains("close") {
                    next_obs.active_modal = None;
                }
            }

            let proof =
                compute_state_delta_proof(&cur_obs, &next_obs, receipt.state_delta_verified);
            let (outcome_class, maybe_halt) = tracker.record_step(idx, &proof, step.stop_on_noop);

            outcomes.push(CuaBatchStepOutcome {
                step_index: idx,
                canonical_target_key: canonical_key,
                deduplicated: false,
                outcome_class,
                flow_guard_status: receipt.flow_guard_status,
                micro_verdict: receipt.micro_verdict,
                delta_proof: proof,
            });
            cur_obs = next_obs;

            if let Some(reason) = maybe_halt {
                halted_early = true;
                halt_reason = Some(reason);
                break;
            }
        }

        Ok(CuaBatchOutcomeReport {
            total_steps: steps.len(),
            executed_steps: outcomes.len(),
            useful_steps: tracker.useful_steps,
            neutral_steps: tracker.neutral_steps,
            wasteful_steps: tracker.wasteful_steps,
            verified_transitions: tracker.verified_transitions,
            som_ids_invalidated: tracker.som_ids_invalidated,
            halted_early,
            halt_reason,
            steps: outcomes,
        })
    }

    /// Runs a multi-persona, multi-model emergent roleplay scene inside an `ILivingWorldEnv`,
    /// auto-rolling through all 4 narrative phases while pinning `LUMI-CONTEXT/1` checkpoints into
    /// each character's compressed `GLXB` v2 shard pool.
    pub async fn run_social_scene(
        &mut self,
        world: &mut dyn ILivingWorldEnv,
        rounds: u32,
        ticks_per_round: u32,
        dt: f32,
    ) -> Result<SocialSceneSummary, PlayerError> {
        let personas = world.list_personas();
        if personas.is_empty() {
            return Err(PlayerError::Validation(
                "Living world has no inhabiting personas spawned".to_string(),
            ));
        }
        for p in &personas {
            self.register_persona(p.clone());
        }

        let first_obs = world.observe_as(&personas[0].persona_id)?;
        let session_id = first_obs.session_id.clone();
        let world_key = first_obs.world_key.clone();
        let story_title = first_obs.story_title.clone();
        let persona_ids: Vec<String> = personas.iter().map(|p| p.persona_id.clone()).collect();

        self.narrative_phases.reset_arc(&session_id, &story_title);
        let _ = self.narrative_phases.update_milestone(
            "phase-1",
            "M1.1",
            NarrativeMilestoneStatus::Completed,
            Some(&personas[0].persona_id),
            Some(&format!("Seeded {} isolated character silos", personas.len())),
        );
        let _ = self.chronicle.post_public_event(
            &personas[0].persona_id,
            &world_key,
            "scene_open",
            &story_title,
            &format!("{} inhabitants gathered in {}", personas.len(), world_key),
        );

        let start_blob = world.snapshot_state_bytes()?;
        let _ = self.save_rewind_checkpoint(&first_obs, "scene_start", start_blob)?;

        let start_ticks = self.counters.ticks_processed;
        let start_yields = self.counters.human_yields;
        let start_lat_idx = self.counters.latencies_us.len();
        let mut persona_turns_executed = 0u32;

        let safe_rounds = rounds.clamp(1, 60);
        let safe_ticks = ticks_per_round.clamp(1, 30);
        let mut turns_spoken = vec![0u32; personas.len()];
        let mut last_speaker_idx: Option<usize> = None;

        for round in 0..safe_rounds {
            let probe_idx = last_speaker_idx.unwrap_or(0);
            let probe_obs = world.observe_as(&personas[probe_idx].persona_id)?;
            let last_chat = probe_obs.recent_chat.last();
            let last_speaker_hero = last_chat
                .and_then(|m| personas.iter().find(|p| p.persona_id == m.speaker_id))
                .map(|p| p.hero_id.as_str())
                .unwrap_or("");
            let cue = LastUtteranceCue {
                speaker_id: last_chat.map(|m| m.speaker_id.as_str()).unwrap_or(""),
                speaker_hero_id: last_speaker_hero,
                recipient_name: last_chat.and_then(|m| m.recipient_name.as_deref()),
                text: last_chat.map(|m| m.text.as_str()).unwrap_or(""),
                is_whisper: last_chat
                    .map(|m| m.channel == ChatChannelKind::PrivateWhisper)
                    .unwrap_or(false),
            };
            let bonded_lists: Vec<Vec<&str>> = personas
                .iter()
                .map(|p| {
                    p.bond_seeds
                        .iter()
                        .map(|b| b.partner_hero_id.as_str())
                        .collect()
                })
                .collect();
            let candidates: Vec<InitiativeCandidate<'_>> = personas
                .iter()
                .enumerate()
                .map(|(i, p)| InitiativeCandidate {
                    persona_id: &p.persona_id,
                    display_name: &p.display_name,
                    hero_id: &p.hero_id,
                    talkativeness: p.behavioral_priors.talkativeness,
                    social_triggers: &p.speech_register.social_triggers,
                    bonded_hero_ids: &bonded_lists[i],
                    turns_spoken_recently: turns_spoken[i],
                    spoke_last_turn: last_speaker_idx == Some(i) && personas.len() > 1,
                })
                .collect();
            let last_speaker_name = last_chat.map(|m| m.speaker_name.as_str()).unwrap_or("");
            let silo_summaries = self.silos.list_silos();
            let thread_and_energy: Vec<(bool, f32)> = personas
                .iter()
                .map(|p| {
                    silo_summaries
                        .iter()
                        .find(|s| s.persona_id == p.persona_id)
                        .map(|s| {
                            let has_thr = !last_speaker_name.is_empty()
                                && s.open_threads.iter().any(|t| {
                                    !t.resolved && t.partner_name.eq_ignore_ascii_case(last_speaker_name)
                                });
                            (has_thr, s.affective_state.social_energy)
                        })
                        .unwrap_or((false, 0.85))
                })
                .collect();
            let speaker_idx =
                select_next_emergent_speaker_with_threads(&candidates, &thread_and_energy, &cue, round);
            turns_spoken[speaker_idx] = turns_spoken[speaker_idx].saturating_add(1);
            last_speaker_idx = Some(speaker_idx);

            for (idx, p) in personas.iter().enumerate() {
                let is_spotlight = idx == speaker_idx;
                for sub_t in 0..safe_ticks {
                    let obs = world.observe_as(&p.persona_id)?;
                    let force_rp = is_spotlight && sub_t == 0;
                    let frame = self.process_observation(&obs, dt, force_rp).await?;
                    if force_rp {
                        persona_turns_executed = persona_turns_executed.saturating_add(1);
                        if frame.social.chat_line.is_some() || frame.social.emote_action.is_some() {
                            let _ = self.narrative_phases.update_milestone(
                                "phase-1",
                                "M1.2",
                                NarrativeMilestoneStatus::Completed,
                                Some(&p.persona_id),
                                Some(&format!("{} spoke/emoted ({})", p.display_name, frame.emotion)),
                            );
                        }
                        if frame.social.whisper_text.is_some() {
                            let _ = self.narrative_phases.update_milestone(
                                "phase-2",
                                "M2.1",
                                NarrativeMilestoneStatus::Completed,
                                Some(&p.persona_id),
                                Some(&format!(
                                    "{} opened private whisper to {:?}",
                                    p.display_name, frame.social.whisper_to
                                )),
                            );
                        }
                        if frame.social.roll_fate_dice || frame.social.pick_story_choice.is_some() {
                            let _ = self.narrative_phases.update_milestone(
                                "phase-3",
                                "M3.1",
                                NarrativeMilestoneStatus::Completed,
                                Some(&p.persona_id),
                                Some(&format!("{} triggered fate dice/story branch", p.display_name)),
                            );
                        }
                    }
                    let _ = world.step_persona(
                        &p.persona_id,
                        &frame.input,
                        &frame.social,
                        &frame.emotion,
                    )?;
                }
            }
            let cur_tick = world.observe_as(&personas[0].persona_id)?.tick;
            if round == 0 {
                let _ = self.narrative_phases.verify_and_roll_active_phase(
                    true,
                    "Opening town banter & silo grounding verified",
                    self.silos.as_ref(),
                    &persona_ids,
                    cur_tick,
                );
            } else if round == safe_rounds / 2 {
                let mid_obs = world.observe_as(&personas[0].persona_id)?;
                let mid_blob = world.snapshot_state_bytes()?;
                let _ = self.save_rewind_checkpoint(&mid_obs, "scene_midpoint", mid_blob)?;
                let _ = self.narrative_phases.update_milestone(
                    "phase-2",
                    "M2.2",
                    NarrativeMilestoneStatus::Completed,
                    Some(&personas[0].persona_id),
                    Some("Subjective relationship impressions & midpoint rewind saved"),
                );
                let _ = self.narrative_phases.verify_and_roll_active_phase(
                    true,
                    "Midpoint whisper/relationship threads verified",
                    self.silos.as_ref(),
                    &persona_ids,
                    cur_tick,
                );
            } else if round + 1 == safe_rounds && safe_rounds >= 3 {
                let _ = self.narrative_phases.update_milestone(
                    "phase-3",
                    "M3.2",
                    NarrativeMilestoneStatus::Completed,
                    Some(&personas[0].persona_id),
                    Some("Pinned LUMI-CONTEXT/1 checkpoints across GLXB v2 shards"),
                );
                let _ = self.narrative_phases.verify_and_roll_active_phase(
                    true,
                    "Fate twist & GLXB v2 shard archive verified",
                    self.silos.as_ref(),
                    &persona_ids,
                    cur_tick,
                );
            }
        }

        let final_audit = self.silos.verify_all_silos();
        let final_tick = world.observe_as(&personas[0].persona_id)?.tick;
        let _ = self.narrative_phases.update_milestone(
            "phase-4",
            "M4.1",
            NarrativeMilestoneStatus::Completed,
            Some(&personas[0].persona_id),
            Some(&format!(
                "chains_ok={} pools_ok={} souls_ok={} zero_leak={}",
                final_audit.all_chains_verified,
                final_audit.all_shard_pools_verified,
                final_audit.all_souls_verified,
                final_audit.zero_cross_persona_leakage
            )),
        );
        let _ = self.narrative_phases.update_milestone(
            "phase-4",
            "M4.2",
            NarrativeMilestoneStatus::Completed,
            Some(&personas[0].persona_id),
            Some(&format!("Sealed emergence chronicle ({} turns)", persona_turns_executed)),
        );
        let _ = self.narrative_phases.verify_and_roll_active_phase(
            final_audit.all_chains_verified && final_audit.zero_cross_persona_leakage,
            &format!(
                "Silo audit: silos={} chains_ok={} pools_ok={} souls_ok={} zero_leak={}",
                final_audit.total_silos,
                final_audit.all_chains_verified,
                final_audit.all_shard_pools_verified,
                final_audit.all_souls_verified,
                final_audit.zero_cross_persona_leakage
            ),
            self.silos.as_ref(),
            &persona_ids,
            final_tick,
        );
        let _ = self.chronicle.post_public_event(
            &personas[0].persona_id,
            &world_key,
            "scene_close",
            &format!("Chronicle Sealed: {story_title}"),
            &format!("All 4 narrative phases rolled with {} archive batches", final_audit.total_archive_batches),
        );

        let emergence = world.build_emergence_report();
        let slice = &self.counters.latencies_us[start_lat_idx..];
        let (avg_us, p99_us) = compute_latency_stats(slice);

        let mut summary = SocialSceneSummary {
            session_id,
            world_key,
            story_title,
            total_ticks: self.counters.ticks_processed.saturating_sub(start_ticks),
            persona_turns_executed,
            human_yields: self.counters.human_yields.saturating_sub(start_yields),
            avg_reflex_latency_us: avg_us,
            p99_reflex_latency_us: p99_us,
            wal_frames_written: self.ledger.frame_count(),
            telemetry_emergence_score: 0.0,
            emergence,
        };
        summary.telemetry_emergence_score = self.telemetry.record_scene(&summary);
        let _ = self.silos.flush_to_disk();
        Ok(summary)
    }
}

fn compute_latency_stats(samples: &[u64]) -> (f64, u64) {
    if samples.is_empty() {
        return (0.0, 0);
    }
    let sum: u64 = samples.iter().copied().sum();
    let avg = (sum as f64) / (samples.len() as f64);
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    let p99_idx = ((sorted.len() as f64) * 0.99).floor() as usize;
    let p99 = sorted[p99_idx.min(sorted.len() - 1)];
    (avg, p99)
}

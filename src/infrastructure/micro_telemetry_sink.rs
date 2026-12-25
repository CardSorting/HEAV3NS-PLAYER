// [LAYER: INFRASTRUCTURE]
//! Native `heav3ns-telemetry` RLVR Emergence Quality Scoring & Privacy-Safe Diagnostics Sink.

use crate::domain::interfaces::ITelemetrySink;
use crate::domain::replay_types::SocialSceneSummary;
use crate::plumbing::crc32::now_ms;
use heav3ns_telemetry::{IRewardScorer, RawToolStep, RawTurnInput, RlvrRewardScorer};
use std::sync::atomic::{AtomicU64, Ordering};

pub struct MicroTelemetrySink {
    scorer: RlvrRewardScorer,
    scenes_recorded: AtomicU64,
}

impl MicroTelemetrySink {
    pub fn new() -> Self {
        Self {
            scorer: RlvrRewardScorer::new(),
            scenes_recorded: AtomicU64::new(0),
        }
    }
}

impl Default for MicroTelemetrySink {
    fn default() -> Self {
        Self::new()
    }
}

impl ITelemetrySink for MicroTelemetrySink {
    fn record_scene(&self, summary: &SocialSceneSummary) -> f64 {
        let succeeded = summary.total_ticks > 0
            && (summary.emergence.total_messages > 0 || summary.human_yields > 0);

        let mut input = RawTurnInput::default();
        input.turn_id = format!("rp-{}-{}", summary.session_id, now_ms());
        input.frame_index = summary.total_ticks;
        input.timestamp_ms = now_ms();
        input.provider = "heav3ns-flow-modal".to_string();
        input.model = "muse-glimmer-roleplay-cohort".to_string();
        input.is_local_provider = true;
        input.harness = "heav3ns-player".to_string();
        input.harness_version = env!("CARGO_PKG_VERSION").to_string();
        input.session_id = summary.session_id.clone();
        input.posture = "roleplay_active".to_string();
        input.turn_kind = "roleplay_emergence_scene".to_string();
        input.outcome = if succeeded { "completed" } else { "failed" }.to_string();
        input.duration_ms = ((summary.total_ticks as f64) * 16.67) as u64;
        input.commands_run = summary.emergence.total_messages.max(1);
        input.commands_failed = 0;
        input.ci_gate_ran = true;
        input.ci_gate_passed = succeeded && summary.emergence.avg_utterance_novelty >= 0.3;
        input.ci_gate_blocking_count = 0;
        input.tool_steps = vec![RawToolStep {
            name: "roleplay.perform_turn".to_string(),
            args: None,
            succeeded,
            denied: false,
            output_truncated: false,
            duration_ms: (summary.avg_reflex_latency_us / 1000.0) as u64,
            error_category: None,
            raw_error_text: None,
        }];

        let (reward, _gov) = self.scorer.score_turn(&input);
        self.scenes_recorded.fetch_add(1, Ordering::Relaxed);
        // Blend verifiable RLVR quality with measured emergence richness
        ((reward.composite_reward * 0.6) + (f64::from(summary.emergence.emergence_index) * 0.4))
            .clamp(-1.0, 1.0)
    }

    fn total_scenes_recorded(&self) -> u64 {
        self.scenes_recorded.load(Ordering::Relaxed)
    }
}

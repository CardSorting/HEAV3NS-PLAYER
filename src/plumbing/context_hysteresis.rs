// [LAYER: PLUMBING]
//! `HEAV3NS-MICRO` 4-Breakpoint Rolling KV Cache & Hysteresis Tactical Memory Folding (0% I/O).
//!
//! Keeps a deterministic, byte-bounded tactical history window for Modal `HEAV3NS-FLOW`
//! (`Muse-Glimmer-1.5-30B-NVFP4`):
//!   - High-water mark (80% of budget): triggers compaction down to low-water mark (55%),
//!     preserving 4 stable prefix anchor facts so Blackwell FP8 KV prefix caching never thrashes.
//!   - Never folds when below high-water mark (hysteresis deadband avoids per-turn prefix churn!).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TacticalTurnEntry {
    pub tick: u64,
    pub summary: String,
    pub is_anchor: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HysteresisFoldReport {
    pub folded: bool,
    pub entries_before: usize,
    pub entries_after: usize,
    pub bytes_before: usize,
    pub bytes_after: usize,
    pub anchor_breakpoints_preserved: usize,
    pub folded_digest: Option<String>,
}

/// Pure hysteresis tactical buffer modeled directly after `HEAV3NS-MICRO` / `HEAV3NS-FLOW` KV folding.
#[derive(Debug, Clone)]
pub struct TacticalContextHysteresis {
    max_bytes: usize,
    high_water_bytes: usize,
    low_water_bytes: usize,
    max_anchors: usize,
    entries: Vec<TacticalTurnEntry>,
    fold_count: u64,
    folded_prefix_summary: String,
}

impl TacticalContextHysteresis {
    pub fn new(max_bytes: usize) -> Self {
        let cap = max_bytes.max(512);
        Self {
            max_bytes: cap,
            high_water_bytes: (cap * 80) / 100,
            low_water_bytes: (cap * 55) / 100,
            max_anchors: 4,
            entries: Vec::new(),
            fold_count: 0,
            folded_prefix_summary: String::new(),
        }
    }

    pub fn current_bytes(&self) -> usize {
        self.folded_prefix_summary.len()
            + self
                .entries
                .iter()
                .map(|e| e.summary.len().saturating_add(16))
                .sum::<usize>()
    }

    pub fn fold_count(&self) -> u64 {
        self.fold_count
    }

    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// Pushes a new tactical turn summary and performs hysteresis folding ONLY if above high-water.
    pub fn push_and_maybe_fold(&mut self, tick: u64, summary: String, is_anchor: bool) -> HysteresisFoldReport {
        // Deduplicate identical pinned anchors so reloads never waste anchor breakpoint slots
        if is_anchor
            && self
                .entries
                .iter()
                .any(|e| e.is_anchor && e.summary == summary)
        {
            let bytes = self.current_bytes();
            let count = self.entries.len();
            return HysteresisFoldReport {
                folded: false,
                entries_before: count,
                entries_after: count,
                bytes_before: bytes,
                bytes_after: bytes,
                anchor_breakpoints_preserved: self.entries.iter().filter(|e| e.is_anchor).count(),
                folded_digest: None,
            };
        }
        self.entries.push(TacticalTurnEntry {
            tick,
            summary,
            is_anchor,
        });

        let bytes_before = self.current_bytes();
        let entries_before = self.entries.len();

        if bytes_before < self.high_water_bytes {
            return HysteresisFoldReport {
                folded: false,
                entries_before,
                entries_after: entries_before,
                bytes_before,
                bytes_after: bytes_before,
                anchor_breakpoints_preserved: self.entries.iter().filter(|e| e.is_anchor).count(),
                folded_digest: None,
            };
        }

        // Preserve up to 4 anchor breakpoints + newest tail entries until <= low_water_bytes
        let mut anchors = Vec::new();
        let mut non_anchors = Vec::new();
        for entry in self.entries.drain(..) {
            if entry.is_anchor && anchors.len() < self.max_anchors {
                anchors.push(entry);
            } else {
                non_anchors.push(entry);
            }
        }

        let mut kept_tail = Vec::new();
        let mut dropped_count = 0usize;
        let mut last_dropped_tick = 0u64;
        let anchor_bytes: usize = anchors
            .iter()
            .map(|a| a.summary.len().saturating_add(16))
            .sum();
        let mut budget_left = self.low_water_bytes.saturating_sub(anchor_bytes.saturating_add(96));

        for entry in non_anchors.into_iter().rev() {
            let cost = entry.summary.len().saturating_add(16);
            if cost <= budget_left {
                budget_left = budget_left.saturating_sub(cost);
                kept_tail.push(entry);
            } else {
                dropped_count += 1;
                last_dropped_tick = last_dropped_tick.max(entry.tick);
            }
        }
        kept_tail.reverse();

        self.fold_count = self.fold_count.saturating_add(1);
        self.folded_prefix_summary = format!(
            "[folded#{}: {} earlier tactical turns compacted up to tick {}]",
            self.fold_count, dropped_count, last_dropped_tick
        );

        let anchor_count = anchors.len();
        self.entries = anchors;
        self.entries.extend(kept_tail);

        let bytes_after = self.current_bytes();
        HysteresisFoldReport {
            folded: true,
            entries_before,
            entries_after: self.entries.len(),
            bytes_before,
            bytes_after,
            anchor_breakpoints_preserved: anchor_count,
            folded_digest: Some(self.folded_prefix_summary.clone()),
        }
    }

    /// Renders a prefix-stable compact context string suitable for Modal `HEAV3NS-FLOW` KV caching:
    /// immutable `ANCHOR` breakpoints come FIRST so `folded_prefix_summary` updates NEVER thrash
    /// the cached KV prefix!
    pub fn render_stable_context(&self) -> String {
        let mut parts = Vec::with_capacity(self.entries.len() + 1);
        for e in self.entries.iter().filter(|e| e.is_anchor) {
            parts.push(format!("ANCHOR@{}:{}", e.tick, e.summary));
        }
        if !self.folded_prefix_summary.is_empty() {
            parts.push(self.folded_prefix_summary.clone());
        }
        for e in self.entries.iter().filter(|e| !e.is_anchor) {
            parts.push(format!("T@{}:{}", e.tick, e.summary));
        }
        let joined = parts.join(" | ");
        if joined.len() > self.max_bytes {
            joined.chars().take(self.max_bytes).collect()
        } else {
            joined
        }
    }
}

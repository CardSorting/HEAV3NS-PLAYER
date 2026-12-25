// [LAYER: PLUMBING]
//! Pure Character Cognitive Silo Memory Math, Ebbinghaus Salience Decay, Spaced-Repetition
//! Reinforcement, `HEAV3NS-MICRO` `TITAN-FIREWALL` Boundary Sanitization, and Cryptographic
//! SHA-256 Per-Character Stream Sealing (`G69`, `G175`–`G180`; 0% I/O, 0 `.unwrap()`).

use heav3ns_micro::plumbing::hash_and_math::fnv1a_32;
use heav3ns_micro::plumbing::prompt_compressor::{
    compress_and_stitch_prompt, PromptCompressionOptions,
};
use heav3ns_micro::plumbing::tenant_stream_seal::{
    canonical_tenant_stream_id, compute_stream_entry_hash, sanitize_tenant_stream_boundary,
    sha256_str_hex, verify_tenant_stream_chain, TenantStreamEnvelope, TenantStreamLane,
    TENANT_STREAM_GENESIS_HASH,
};
use heav3ns_micro::plumbing::titan_firewall::{
    scan_prompt_injection_and_delimiters, TitanVerdict,
};
use meow_joy::plumbing::secret_redactor::DeterministicSecretRedactor;
use std::collections::BTreeSet;

pub const SILO_GENESIS_HASH: &str = TENANT_STREAM_GENESIS_HASH;

/// Result of passing untrusted dialogue, whisper, or external memory text through
/// `HEAV3NS-MICRO` `TITAN-FIREWALL` Stage 1, cross-stream boundary scrubbing, and
/// `meow-joy` `DeterministicSecretRedactor`.
#[derive(Debug, Clone)]
pub struct MemoryFirewallInspection {
    pub sanitized_text: String,
    pub blocked: bool,
    pub scrubbed: bool,
    pub secret_redacted: bool,
    pub threat_reason: Option<String>,
}

/// Inspects, redacts credentials, and sanitizes text before it can enter a character's cognitive silo (`G69`, `G180`).
pub fn inspect_and_sanitize_memory_text(raw: &str) -> MemoryFirewallInspection {
    if let Some((verdict, category, detail)) = scan_prompt_injection_and_delimiters(raw) {
        if matches!(verdict, TitanVerdict::Block | TitanVerdict::Quarantine) {
            return MemoryFirewallInspection {
                sanitized_text: String::new(),
                blocked: true,
                scrubbed: true,
                secret_redacted: false,
                threat_reason: Some(format!("{category:?}: {detail}")),
            };
        }
    }
    let scrubbed = sanitize_tenant_stream_boundary(raw);
    let was_scrubbed = scrubbed != raw;
    let redacted = DeterministicSecretRedactor::redact(&scrubbed);
    let secret_redacted = redacted != scrubbed;
    MemoryFirewallInspection {
        sanitized_text: redacted.trim().to_string(),
        blocked: false,
        scrubbed: was_scrubbed,
        secret_redacted,
        threat_reason: None,
    }
}

/// Computes the deterministic FNV-1a Soul Vault integrity digest matching `HEAV3NS-MICRO` `SoulProfile`.
pub fn compute_soul_integrity_hash(axioms: &[String]) -> String {
    format!("{:08x}", fnv1a_32(axioms.join("|").as_bytes()))
}

/// Applies `HEAV3NS-MICRO` Dynamic Batched & Stitched Pyramid Prompt Compression (`G111`–`G118`):
/// stabilizes volatile KV prefixes, deduplicates repeated lines, preserves critical anchors, and
/// returns `(compressed_text, tokens_saved, was_compressed)`.
pub fn compress_roleplay_context(
    raw_context: &str,
    token_budget: usize,
    spill_id: Option<String>,
) -> (String, usize, bool) {
    let res = compress_and_stitch_prompt(
        raw_context,
        &PromptCompressionOptions {
            token_budget: token_budget.max(384),
            batch_target_chars: 1_800,
            restructure_prefix: true,
            spill_id,
        },
    );
    (res.output, res.tokens_saved, res.was_compressed)
}

/// Computes initial salience (`0.10..=1.0`) for an experienced roleplay event.
pub fn compute_event_salience(
    base: f32,
    is_whisper: bool,
    is_fate_or_choice: bool,
    novelty: f32,
    trigger_matched: bool,
) -> f32 {
    let mut s = base.clamp(0.1, 0.9);
    if is_whisper {
        s += 0.24;
    }
    if is_fate_or_choice {
        s += 0.16;
    }
    s += novelty.clamp(0.0, 1.0) * 0.14;
    if trigger_matched {
        s += 0.15;
    }
    s.clamp(0.10, 1.0)
}

/// Ebbinghaus-inspired retention curve with spaced-repetition reinforcement.
/// Pinned `CoreIdentity` anchors never decay (`1.0`).
pub fn compute_effective_strength(
    base_salience: f32,
    recall_count: u32,
    age_ticks: u64,
    pinned: bool,
) -> f32 {
    if pinned {
        return 1.0;
    }
    // Stability grows with each spaced recall (half-life stretches from ~300 ticks up to ~3000+ ticks)
    let stability_ticks = 300.0 + (recall_count as f32) * 260.0 + base_salience * 420.0;
    let decay = (-(age_ticks as f32) / stability_ticks.max(60.0)).exp();
    let reinforcement_bonus = ((recall_count as f32) * 0.045).min(0.25);
    (base_salience * (0.28 + 0.72 * decay) + reinforcement_bonus).clamp(0.05, 1.0)
}

/// Lightweight normalized token set for deterministic subjective memory retrieval.
pub fn memory_tokens(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .map(|w| w.to_ascii_lowercase())
        .filter(|w| w.len() >= 3)
        .collect()
}

/// Scores how relevant a stored memory is to the character's current social situation.
pub fn score_subjective_relevance(
    memory_text: &str,
    context_tokens: &BTreeSet<String>,
    subject_matches_nearby: bool,
    world_matches: bool,
    effective_strength: f32,
    is_whisper_or_secret: bool,
) -> f32 {
    let mem_toks = memory_tokens(memory_text);
    let overlap = if context_tokens.is_empty() || mem_toks.is_empty() {
        0.0
    } else {
        let inter = mem_toks.intersection(context_tokens).count() as f32;
        (inter / (mem_toks.len().min(context_tokens.len()).max(1) as f32)).min(1.0)
    };
    let subject_bonus = if subject_matches_nearby { 0.30 } else { 0.0 };
    let world_bonus = if world_matches { 0.10 } else { 0.0 };
    let secret_bonus = if is_whisper_or_secret { 0.14 } else { 0.0 };
    (effective_strength * 0.48 + overlap * 0.28 + subject_bonus + world_bonus + secret_bonus)
        .clamp(0.0, 1.5)
}

/// Stamps a tamper-evident SHA-256 hash-chained `TenantStreamEnvelope` for a character's silo lane.
#[allow(clippy::too_many_arguments)]
pub fn seal_character_silo_envelope(
    prev_hash: &str,
    persona_id: &str,
    lane: TenantStreamLane,
    sub_lane_tag: &str,
    seq: u64,
    event_kind: &str,
    payload_text: &str,
    timestamp_ms: u64,
) -> TenantStreamEnvelope {
    let stream_id = canonical_tenant_stream_id(persona_id, lane, Some(sub_lane_tag));
    let payload_sha256 = sha256_str_hex(payload_text);
    let entry_hash = compute_stream_entry_hash(
        prev_hash,
        persona_id,
        lane,
        &stream_id,
        Some(sub_lane_tag),
        event_kind,
        seq,
        &payload_sha256,
    );
    TenantStreamEnvelope {
        tenant_bot_id: persona_id.to_string(),
        stream_lane: lane,
        stream_id,
        job_id: Some(sub_lane_tag.to_string()),
        event_kind: event_kind.to_string(),
        stream_seq: seq,
        payload_sha256,
        prev_hash: prev_hash.to_string(),
        entry_hash,
        timestamp_ms,
    }
}

/// Verifies monotonic sequencing, strict single-character ownership, lane isolation,
/// and SHA-256 hash-chain integrity across a character silo's envelopes (`G179`).
pub fn verify_character_silo_chain(
    expected_persona_id: &str,
    expected_lane: TenantStreamLane,
    envelopes: &[TenantStreamEnvelope],
) -> Result<(), String> {
    verify_tenant_stream_chain(expected_persona_id, expected_lane, envelopes)
}

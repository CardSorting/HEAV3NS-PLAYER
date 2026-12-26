// [LAYER: DOMAIN]
//! Pure Domain Contracts for Per-Character Cognitive Silos, `GLXB` v2 Sharded Context Pools,
//! 5-Tier Padded Room Containment Ladder, `LUMI-MEMORY/1` Recall Packets, Consolidation Reports,
//! and Isolation Audits (0% I/O, 0 `.unwrap()`).

use crate::plumbing::affect_and_rhythm::{AffectiveState, ConversationalThread};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// 5-Tier Per-Character Isolation & Containment Ladder mirroring `HEAV3NS-MICRO` `IsolationTier`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum PersonaIsolationTier {
    #[default]
    Nominal,
    Monitored,
    Restricted,
    Quarantined,
    Frozen,
}

impl PersonaIsolationTier {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Nominal => "nominal",
            Self::Monitored => "monitored",
            Self::Restricted => "restricted",
            Self::Quarantined => "quarantined",
            Self::Frozen => "frozen",
        }
    }

    pub const fn blocks_live_speech(self) -> bool {
        matches!(self, Self::Quarantined | Self::Frozen)
    }
}

/// Tiered memory taxonomy per character silo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacterMemoryTier {
    /// Immutable identity & secret agenda anchors (never decay, always pinned).
    CoreIdentity,
    /// Ephemeral recent turns held in working KV hysteresis window.
    Working,
    /// Personally witnessed events, conversations, emotes, and fate dice twists.
    Episodic,
    /// Consolidated long-term semantic takeaways distilled from older episodes.
    SemanticSummary,
    /// Private `/w` whispers strictly sealed to sender & recipient.
    SecretWhisper,
    /// Subjective impressions and evolving trust notes about another inhabitant.
    RelationshipImpression,
    /// Private inner thoughts and plans — NEVER exposed to any other character.
    InnerMonologue,
}

/// Strictly segregated stream lanes per character (mapped onto `HEAV3NS-MICRO` `TenantStreamLane`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacterMemoryLane {
    PublicWitnessed,
    PrivateWhisper,
    InnerMonologue,
    EpisodicVault,
}

impl CharacterMemoryLane {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PublicWitnessed => "public_witnessed",
            Self::PrivateWhisper => "private_whisper",
            Self::InnerMonologue => "inner_monologue",
            Self::EpisodicVault => "episodic_vault",
        }
    }
}

/// Individual subjective memory stored inside a single character's cognitive silo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterMemoryRecord {
    pub memory_id: String,
    pub persona_id: String,
    pub tier: CharacterMemoryTier,
    pub lane: CharacterMemoryLane,
    pub key: String,
    pub content: String,
    #[serde(default)]
    pub subject_persona: Option<String>,
    pub world_key: String,
    pub salience: f32,
    pub recall_count: u32,
    pub created_tick: u64,
    pub last_recalled_tick: u64,
    pub timestamp_ms: u64,
    pub pinned: bool,
}

/// Summary of one character's `GLXB` v2 Compressed 8-Shard JSONB Context Pool (`G119`–`G126`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PersonaContextPoolSummary {
    pub persona_id: String,
    pub shard_count: usize,
    pub active_shards: usize,
    pub total_batches: usize,
    pub pinned_batches: usize,
    pub total_compressed_bytes: usize,
    pub total_raw_bytes: usize,
    pub compression_ratio: f32,
    pub total_evicted_batches: u64,
    pub total_sweeps: u64,
    pub shards_sha256_verified: bool,
}

/// Single retrieved batch hit from a character's `GLXB` v2 sharded archive pool.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextPoolQueryHit {
    pub batch_id: String,
    pub kind: String,
    pub heading: String,
    pub content: String,
    pub anchors: Vec<String>,
    pub sha256: String,
    pub pinned: bool,
    pub score: f32,
}

/// Result of sweeping expired/over-budget batches from a character's `GLXB` v2 shard pool.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ContextPoolSweepReport {
    pub persona_id: String,
    pub batches_before: usize,
    pub batches_after: usize,
    pub evicted_expired: usize,
    pub evicted_over_budget: usize,
    pub bytes_after: usize,
}

/// Per-character Padded Room Containment snapshot (`HEAV3NS-MICRO` `PaddedRoomManager` parity).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiloContainmentStatus {
    pub persona_id: String,
    pub tier: PersonaIsolationTier,
    pub total_escalations: u64,
    pub firewall_blocks: u64,
    pub last_violation_reason: Option<String>,
    pub blocks_live_speech: bool,
}

/// Subjective context bundle retrieved from ONE character's silo right before its LLM turn.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MemoryRecallPacket {
    pub persona_id: String,
    pub isolation_tier: PersonaIsolationTier,
    pub recalled_memories: Vec<CharacterMemoryRecord>,
    pub archive_hits: Vec<ContextPoolQueryHit>,
    pub lumi_memory_envelope: String,
    pub working_kv_context: String,
    #[serde(default)]
    pub affective_state: AffectiveState,
    #[serde(default)]
    pub open_threads: Vec<ConversationalThread>,
    pub recall_hits: usize,
    pub firewall_blocks_total: u64,
}

/// Outcome of distilling older low-salience episodic memories into a compact semantic summary
/// AND spilling the rolled checkpoint into the character's `GLXB` v2 compressed shard pool.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiloConsolidationReport {
    pub persona_id: String,
    pub memories_before: usize,
    pub memories_after: usize,
    pub distilled_count: usize,
    pub pinned_preserved: usize,
    pub summary_key: Option<String>,
    pub archive_batch_id: Option<String>,
}

/// High-level health, epistemic boundary, shard pool, containment, and memory metrics for one silo.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonaSiloSummary {
    pub persona_id: String,
    pub display_name: String,
    pub model_id: String,
    pub isolation_tier: PersonaIsolationTier,
    pub total_memories: usize,
    pub pinned_anchors: usize,
    pub secret_whispers: usize,
    pub inner_monologues: usize,
    pub semantic_summaries: usize,
    pub working_kv_bytes: usize,
    pub working_kv_folds: u64,
    pub arena_allocated_bytes: usize,
    pub model_context_window_tokens: usize,
    pub last_chronicle_epoch: u64,
    pub chain_lengths: BTreeMap<String, u64>,
    pub chain_verified: bool,
    pub soul_integrity_hash: String,
    pub soul_integrity_verified: bool,
    pub firewall_blocks: u64,
    pub firewall_scrubs: u64,
    pub secrets_redacted: u64,
    pub consolidations: u64,
    pub total_recalls: u64,
    #[serde(default)]
    pub affective_state: AffectiveState,
    #[serde(default)]
    pub open_threads_count: usize,
    #[serde(default)]
    pub open_threads: Vec<ConversationalThread>,
    pub context_pool: PersonaContextPoolSummary,
}

/// Cryptographic, Soul Vault, shard-integrity & epistemic isolation audit across all active silos.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiloIsolationAuditReport {
    pub total_silos: usize,
    pub all_chains_verified: bool,
    pub all_shard_pools_verified: bool,
    pub all_souls_verified: bool,
    pub zero_cross_persona_leakage: bool,
    pub total_firewall_blocks: u64,
    pub total_secrets_redacted: u64,
    pub total_memories_across_silos: usize,
    pub total_archive_batches: usize,
    pub per_silo: Vec<PersonaSiloSummary>,
    pub violations: Vec<String>,
}

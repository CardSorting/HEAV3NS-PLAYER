// [LAYER: INFRASTRUCTURE]
//! Per-Character Cognitive Silo Internal State, `SoulProfile` Vault Integrity (`HEAV3NS-MICRO`
//! parity), Consolidation Engine, and Persistence DTOs (`< 450` lines, 0 `.unwrap()`).

use crate::domain::persona_types::AgentPersona;
use crate::domain::silo_types::{
    CharacterMemoryLane, CharacterMemoryRecord, CharacterMemoryTier, PersonaContextPoolSummary,
    PersonaIsolationTier, PersonaSiloSummary, SiloConsolidationReport,
};
pub(crate) use crate::infrastructure::silo_pool_support::{
    build_persona_soul_profile, from_micro_tier, map_to_tenant_lane, model_context_budget_for,
    to_micro_tier,
};
use crate::plumbing::affect_and_rhythm::{
    compute_witnessed_affect_impulse, detect_open_thread, prune_stale_threads,
    should_resolve_thread, synthesize_stanford_reflection, upsert_open_thread, AffectiveState,
    ConversationalThread,
};
use crate::plumbing::context_hysteresis::TacticalContextHysteresis;
use crate::plumbing::crc32::now_ms;
use crate::plumbing::silo_memory_math::{
    compute_effective_strength, compute_soul_integrity_hash, memory_tokens,
    score_subjective_relevance, seal_character_silo_envelope, verify_character_silo_chain,
    SILO_GENESIS_HASH,
};
use heav3ns_micro::domain::compaction::CONTEXT_CHECKPOINT_PREFIX;
use heav3ns_micro::plumbing::tenant_stream_seal::TenantStreamEnvelope;
use heav3ns_micro::session::{ArenaAllocator, MemoryEntry, MemoryStore};
use heav3ns_micro::tools::{SoulProfile, ToolLoopBreaker};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub(crate) const MAX_ACTIVE_SILOS: usize = 32;
pub(crate) const MAX_CHAIN_ENVELOPES_PER_LANE: usize = 256;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct PersistedLaneChain {
    pub last_seq: u64,
    pub last_hash: String,
    pub envelopes: Vec<TenantStreamEnvelope>,
}

impl Default for PersistedLaneChain {
    fn default() -> Self {
        Self {
            last_seq: 0,
            last_hash: SILO_GENESIS_HASH.to_string(),
            envelopes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct PersistedCharacterSilo {
    pub persona_id: String,
    pub display_name: String,
    #[serde(default)]
    pub hero_id: String,
    pub model_id: String,
    #[serde(default)]
    pub soul_profile: Option<SoulProfile>,
    pub memories: Vec<CharacterMemoryRecord>,
    pub lumi_entries: Vec<MemoryEntry>,
    pub seen_chat_seqs: Vec<u64>,
    #[serde(default)]
    pub high_water_chat_seq: u64,
    pub chains: BTreeMap<String, PersistedLaneChain>,
    pub firewall_blocks: u64,
    pub firewall_scrubs: u64,
    #[serde(default)]
    pub secrets_redacted: u64,
    #[serde(default)]
    pub last_chronicle_epoch: u64,
    pub consolidations: u64,
    pub total_recalls: u64,
    pub next_mem_seq: u64,
    #[serde(default)]
    pub affective_state: AffectiveState,
    #[serde(default)]
    pub open_threads: Vec<ConversationalThread>,
    #[serde(default)]
    pub isolation_tier: PersonaIsolationTier,
    #[serde(default)]
    pub isolation_reason: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct PersistedSiloPoolSnapshot {
    pub version: u32,
    pub silos: Vec<PersistedCharacterSilo>,
}

pub(crate) struct CharacterSilo {
    pub persona_id: String,
    pub display_name: String,
    pub hero_id: String,
    pub model_id: String,
    pub soul_profile: SoulProfile,
    pub lumi_store: MemoryStore,
    pub arena: ArenaAllocator,
    pub loop_breaker: ToolLoopBreaker,
    pub hysteresis: TacticalContextHysteresis,
    pub memories: Vec<CharacterMemoryRecord>,
    pub seen_chat_seqs: BTreeSet<u64>,
    pub high_water_chat_seq: u64,
    pub chains: BTreeMap<CharacterMemoryLane, PersistedLaneChain>,
    pub firewall_blocks: u64,
    pub firewall_scrubs: u64,
    pub secrets_redacted: u64,
    pub last_chronicle_epoch: u64,
    pub consolidations: u64,
    pub total_recalls: u64,
    pub next_mem_seq: u64,
    pub affective_state: AffectiveState,
    pub open_threads: Vec<ConversationalThread>,
}

impl CharacterSilo {
    pub(crate) fn new_from_persona(persona: &AgentPersona) -> Self {
        let soul_profile = build_persona_soul_profile(persona);
        let mut silo = Self {
            persona_id: persona.persona_id.clone(),
            display_name: persona.display_name.clone(),
            hero_id: persona.hero_id.clone(),
            model_id: persona.model_id.clone(),
            soul_profile,
            lumi_store: MemoryStore::new(),
            arena: ArenaAllocator::default(),
            loop_breaker: ToolLoopBreaker::default(),
            hysteresis: TacticalContextHysteresis::new(2_048),
            memories: Vec::new(),
            seen_chat_seqs: BTreeSet::new(),
            high_water_chat_seq: 0,
            chains: BTreeMap::new(),
            firewall_blocks: 0,
            firewall_scrubs: 0,
            secrets_redacted: 0,
            last_chronicle_epoch: 0,
            consolidations: 0,
            total_recalls: 0,
            next_mem_seq: 1,
            affective_state: AffectiveState::baseline_for_hero(&persona.hero_id),
            open_threads: Vec::new(),
        };
        let id_text = format!(
            "I am {} ({} · {}). Archetype: {}. Voice: {}.",
            persona.display_name,
            persona.class_title,
            persona.hero_id,
            persona.archetype,
            persona.voice_style
        );
        let _ = silo.append_memory_unchecked(
            CharacterMemoryTier::CoreIdentity,
            CharacterMemoryLane::EpisodicVault,
            "core:identity",
            &id_text,
            None,
            &persona.favorite_world,
            0,
            1.0,
            true,
        );
        let agenda_text = format!("My personal agenda: {}", persona.secret_agenda);
        let _ = silo.append_memory_unchecked(
            CharacterMemoryTier::CoreIdentity,
            CharacterMemoryLane::InnerMonologue,
            "core:agenda",
            &agenda_text,
            None,
            &persona.favorite_world,
            0,
            1.0,
            true,
        );
        let _ = silo.hysteresis.push_and_maybe_fold(0, id_text, true);
        let _ = silo.hysteresis.push_and_maybe_fold(0, agenda_text, true);
        silo
    }

    pub(crate) fn verify_soul_integrity(&self) -> bool {
        let expected = compute_soul_integrity_hash(&self.soul_profile.axioms);
        !self.soul_profile.axioms.is_empty() && expected == self.soul_profile.integrity_hash
    }

    /// Hermetic per-character loop breaker (`G1` — zero cross-persona contamination).
    pub(crate) fn check_loop_signature(&mut self, signature: &str) -> bool {
        let mut args = Map::new();
        args.insert("sig".to_string(), json!(signature));
        self.loop_breaker
            .record_and_check("persona.turn", &args, false)
            .is_err()
    }

    /// Bounded O(1)-RAM chat sequence deduplication (`<= 512` recent seqs + high-water mark).
    pub(crate) fn mark_chat_seq_seen(&mut self, seq: u64) -> bool {
        let floor = self.high_water_chat_seq.saturating_sub(512);
        if (seq > 0 && seq < floor) || self.seen_chat_seqs.contains(&seq) {
            return false;
        }
        self.seen_chat_seqs.insert(seq);
        if seq > self.high_water_chat_seq {
            self.high_water_chat_seq = seq;
            let trim_below = self.high_water_chat_seq.saturating_sub(512);
            self.seen_chat_seqs.retain(|&s| s >= trim_below);
        }
        true
    }

    /// Updates continuous PAD affective state & unresolved conversational threads when witnessing an event.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn apply_witnessed_affect_and_threads(
        &mut self,
        speaker_name: &str,
        speaker_emotion: &str,
        text: &str,
        is_whisper: bool,
        is_fate_or_choice: bool,
        directly_addressed: bool,
        partner_affinity: f32,
        tick: u64,
    ) {
        let (dv, da, dd, de) = compute_witnessed_affect_impulse(
            text,
            speaker_emotion,
            is_whisper,
            is_fate_or_choice,
            directly_addressed,
            partner_affinity,
        );
        self.affective_state
            .apply_impulse(&self.hero_id, dv, da, dd, de);

        for thr in &mut self.open_threads {
            if should_resolve_thread(thr, speaker_name, text) {
                thr.resolved = true;
            }
        }
        if !speaker_name.eq_ignore_ascii_case(&self.display_name) {
            if let Some(new_thr) = detect_open_thread(speaker_name, text, is_whisper, tick) {
                upsert_open_thread(&mut self.open_threads, new_thr, tick);
                return;
            }
        }
        prune_stale_threads(&mut self.open_threads, tick);
    }

    /// Updates social energy (recharging during quiet listening) and resolves threads addressed when THIS character speaks.
    pub(crate) fn apply_spoken_affect_and_threads(
        &mut self,
        text: &str,
        is_whisper: bool,
        is_quiet_rest: bool,
    ) {
        let (dv, da, dd, de) = if is_quiet_rest {
            (0.02, -0.06, 0.00, 0.24)
        } else if is_whisper {
            (0.05, 0.08, 0.06, -0.05)
        } else {
            (0.04, 0.06, 0.04, -0.06)
        };
        self.affective_state
            .apply_impulse(&self.hero_id, dv, da, dd, de);
        for thr in &mut self.open_threads {
            if should_resolve_thread(thr, &self.display_name, text) {
                thr.resolved = true;
            }
        }
    }

    /// Ranks and reinforces this character's top subjective memories for the current scene context.
    pub(crate) fn recall_subjective_memories(
        &mut self,
        ctx_str: &str,
        nearby_names: &[String],
        world_key: &str,
        tick: u64,
        max_items: usize,
    ) -> Vec<CharacterMemoryRecord> {
        let ctx_tokens = memory_tokens(ctx_str);
        let mut scored: Vec<(usize, f32)> = self
            .memories
            .iter()
            .enumerate()
            .map(|(idx, m)| {
                let eff = compute_effective_strength(
                    m.salience,
                    m.recall_count,
                    tick.saturating_sub(m.last_recalled_tick),
                    m.pinned,
                );
                let subj_match = m
                    .subject_persona
                    .as_deref()
                    .map(|s| nearby_names.iter().any(|n| n.eq_ignore_ascii_case(s)))
                    .unwrap_or(false);
                let score = score_subjective_relevance(
                    &m.content,
                    &ctx_tokens,
                    subj_match,
                    m.world_key == world_key,
                    eff,
                    matches!(
                        m.tier,
                        CharacterMemoryTier::SecretWhisper | CharacterMemoryTier::CoreIdentity
                    ),
                );
                (idx, score)
            })
            .collect();
        scored.sort_by(|a, b| b.1.total_cmp(&a.1));

        let limit = max_items.clamp(1, 16);
        let mut recalled = Vec::with_capacity(limit);
        for (idx, _) in scored.into_iter().take(limit) {
            if let Some(m) = self.memories.get_mut(idx) {
                m.recall_count = m.recall_count.saturating_add(1);
                m.last_recalled_tick = tick;
                recalled.push(m.clone());
            }
        }
        self.total_recalls = self.total_recalls.saturating_add(1);
        recalled
    }

    fn append_chain(&mut self, lane: CharacterMemoryLane, event_kind: &str, payload: &str) {
        let entry = self.chains.entry(lane).or_default();
        let next_seq = entry.last_seq.saturating_add(1);
        let env = seal_character_silo_envelope(
            &entry.last_hash,
            &self.persona_id,
            map_to_tenant_lane(lane),
            lane.as_str(),
            next_seq,
            event_kind,
            payload,
            now_ms(),
        );
        entry.last_seq = next_seq;
        entry.last_hash = env.entry_hash.clone();
        if entry.envelopes.len() >= MAX_CHAIN_ENVELOPES_PER_LANE {
            entry.envelopes.remove(0);
        }
        entry.envelopes.push(env);
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn append_memory_unchecked(
        &mut self,
        tier: CharacterMemoryTier,
        lane: CharacterMemoryLane,
        key: &str,
        clean_content: &str,
        subject_persona: Option<&str>,
        world_key: &str,
        tick: u64,
        salience: f32,
        pinned: bool,
    ) -> CharacterMemoryRecord {
        let mem_id = format!("mem-{}-{}", self.persona_id, self.next_mem_seq);
        self.next_mem_seq = self.next_mem_seq.saturating_add(1);
        let rec = CharacterMemoryRecord {
            memory_id: mem_id,
            persona_id: self.persona_id.clone(),
            tier,
            lane,
            key: key.to_string(),
            content: clean_content.to_string(),
            subject_persona: subject_persona.map(ToString::to_string),
            world_key: world_key.to_string(),
            salience: salience.clamp(0.10, 1.0),
            recall_count: 0,
            created_tick: tick,
            last_recalled_tick: tick,
            timestamp_ms: now_ms(),
            pinned,
        };
        let cat = format!("{:?}:{}", tier, lane.as_str());
        self.lumi_store.save_memory(key, clean_content, cat);
        let _ = self.arena.allocate_node(tick as u32, clean_content.len() as u32);
        self.append_chain(lane, &format!("memory:{tier:?}"), clean_content);
        self.memories.push(rec.clone());
        rec
    }

    pub(crate) fn consolidate_with_archive_payload(
        &mut self,
        current_tick: u64,
    ) -> (SiloConsolidationReport, Option<(String, String, String)>) {
        let before = self.memories.len();
        if before <= 16 {
            let pinned = self.memories.iter().filter(|m| m.pinned).count();
            return (
                SiloConsolidationReport {
                    persona_id: self.persona_id.clone(),
                    memories_before: before,
                    memories_after: before,
                    distilled_count: 0,
                    pinned_preserved: pinned,
                    summary_key: None,
                    archive_batch_id: None,
                },
                None,
            );
        }

        let mut keep = Vec::with_capacity(before);
        let mut candidates = Vec::new();
        for m in self.memories.drain(..) {
            if m.pinned
                || matches!(
                    m.tier,
                    CharacterMemoryTier::CoreIdentity
                        | CharacterMemoryTier::SecretWhisper
                        | CharacterMemoryTier::SemanticSummary
                )
            {
                keep.push(m);
            } else {
                candidates.push(m);
            }
        }

        candidates.sort_by(|a, b| {
            let sa = compute_effective_strength(
                a.salience,
                a.recall_count,
                current_tick.saturating_sub(a.last_recalled_tick),
                a.pinned,
            );
            let sb = compute_effective_strength(
                b.salience,
                b.recall_count,
                current_tick.saturating_sub(b.last_recalled_tick),
                b.pinned,
            );
            sb.total_cmp(&sa)
        });

        let split_at = candidates.len().min(12);
        let distilled: Vec<CharacterMemoryRecord> = candidates.split_off(split_at);
        keep.extend(candidates);
        let distilled_count = distilled.len();
        self.memories = keep;

        if distilled_count > 0 {
            let full_lines: Vec<String> = distilled
                .iter()
                .map(|m| format!("[t{}|{}] {}", m.created_tick, m.world_key, m.content))
                .collect();
            let distilled_tuples: Vec<(Option<String>, String, bool)> = distilled
                .iter()
                .map(|m| {
                    (
                        m.subject_persona.clone(),
                        m.content.clone(),
                        m.tier == CharacterMemoryTier::SecretWhisper,
                    )
                })
                .collect();
            let world = distilled
                .first()
                .map(|m| m.world_key.clone())
                .unwrap_or_else(|| "elrios".to_string());
            let key = format!("semantic:reflection:{current_tick}");
            let summary = synthesize_stanford_reflection(
                &self.display_name,
                &distilled_tuples,
                &self.affective_state,
                &world,
                current_tick,
            );
            let _ = self.append_memory_unchecked(
                CharacterMemoryTier::SemanticSummary,
                CharacterMemoryLane::EpisodicVault,
                &key,
                &summary,
                None,
                &world,
                current_tick,
                0.76,
                false,
            );
            self.consolidations = self.consolidations.saturating_add(1);
            let batch_id = format!(
                "consolidate:{}:{current_tick}:{}",
                self.persona_id, self.consolidations
            );
            let heading = format!(
                "Consolidated Episodic Archive (tick {current_tick}, {distilled_count} items)"
            );
            let body = format!("{CONTEXT_CHECKPOINT_PREFIX}\n{summary}\n{}", full_lines.join("\n"));
            let pinned = self.memories.iter().filter(|m| m.pinned).count();
            return (
                SiloConsolidationReport {
                    persona_id: self.persona_id.clone(),
                    memories_before: before,
                    memories_after: self.memories.len(),
                    distilled_count,
                    pinned_preserved: pinned,
                    summary_key: Some(key),
                    archive_batch_id: Some(batch_id.clone()),
                },
                Some((batch_id, heading, body)),
            );
        }

        let pinned = self.memories.iter().filter(|m| m.pinned).count();
        (
            SiloConsolidationReport {
                persona_id: self.persona_id.clone(),
                memories_before: before,
                memories_after: self.memories.len(),
                distilled_count: 0,
                pinned_preserved: pinned,
                summary_key: None,
                archive_batch_id: None,
            },
            None,
        )
    }

    pub(crate) fn verify_chains(&self) -> (bool, Vec<String>) {
        let mut errs = Vec::new();
        for (&lane, ch) in &self.chains {
            if let Err(e) = verify_character_silo_chain(
                &self.persona_id,
                map_to_tenant_lane(lane),
                &ch.envelopes,
            ) {
                errs.push(e);
            }
        }
        for m in &self.memories {
            if m.persona_id != self.persona_id {
                errs.push(format!(
                    "SILO_OWNERSHIP_LEAK: silo '{}' contains memory '{}' owned by '{}'",
                    self.persona_id, m.memory_id, m.persona_id
                ));
            }
        }
        if !self.verify_soul_integrity() {
            errs.push(format!(
                "SOUL_INTEGRITY_TAMPERED: persona '{}' soul hash mismatch",
                self.persona_id
            ));
        }
        (errs.is_empty(), errs)
    }

    pub(crate) fn summary(
        &self,
        tier: PersonaIsolationTier,
        context_pool: PersonaContextPoolSummary,
    ) -> PersonaSiloSummary {
        let (verified, _) = self.verify_chains();
        let chain_lengths = self
            .chains
            .iter()
            .map(|(k, v)| (k.as_str().to_string(), v.last_seq))
            .collect();
        PersonaSiloSummary {
            persona_id: self.persona_id.clone(),
            display_name: self.display_name.clone(),
            model_id: self.model_id.clone(),
            isolation_tier: tier,
            total_memories: self.memories.len(),
            pinned_anchors: self.memories.iter().filter(|m| m.pinned).count(),
            secret_whispers: self
                .memories
                .iter()
                .filter(|m| m.tier == CharacterMemoryTier::SecretWhisper)
                .count(),
            inner_monologues: self
                .memories
                .iter()
                .filter(|m| m.tier == CharacterMemoryTier::InnerMonologue)
                .count(),
            semantic_summaries: self
                .memories
                .iter()
                .filter(|m| m.tier == CharacterMemoryTier::SemanticSummary)
                .count(),
            working_kv_bytes: self.hysteresis.current_bytes(),
            working_kv_folds: self.hysteresis.fold_count(),
            arena_allocated_bytes: self.arena.snapshot().allocated_bytes,
            model_context_window_tokens: model_context_budget_for(&self.model_id).context_window_tokens,
            last_chronicle_epoch: self.last_chronicle_epoch,
            chain_lengths,
            chain_verified: verified,
            soul_integrity_hash: self.soul_profile.integrity_hash.clone(),
            soul_integrity_verified: self.verify_soul_integrity(),
            firewall_blocks: self.firewall_blocks,
            firewall_scrubs: self.firewall_scrubs,
            secrets_redacted: self.secrets_redacted,
            consolidations: self.consolidations,
            total_recalls: self.total_recalls,
            affective_state: self.affective_state.clone(),
            open_threads_count: self.open_threads.iter().filter(|t| !t.resolved).count(),
            open_threads: self.open_threads.iter().filter(|t| !t.resolved).cloned().collect(),
            context_pool,
        }
    }

    pub(crate) fn to_persisted(
        &self,
        isolation_tier: PersonaIsolationTier,
        isolation_reason: Option<String>,
    ) -> PersistedCharacterSilo {
        let chains = self
            .chains
            .iter()
            .map(|(k, v)| (k.as_str().to_string(), v.clone()))
            .collect();
        PersistedCharacterSilo {
            persona_id: self.persona_id.clone(),
            display_name: self.display_name.clone(),
            hero_id: self.hero_id.clone(),
            model_id: self.model_id.clone(),
            soul_profile: Some(self.soul_profile.clone()),
            memories: self.memories.clone(),
            lumi_entries: self.lumi_store.list_memories(),
            seen_chat_seqs: self.seen_chat_seqs.iter().copied().collect(),
            high_water_chat_seq: self.high_water_chat_seq,
            chains,
            firewall_blocks: self.firewall_blocks,
            firewall_scrubs: self.firewall_scrubs,
            secrets_redacted: self.secrets_redacted,
            last_chronicle_epoch: self.last_chronicle_epoch,
            consolidations: self.consolidations,
            total_recalls: self.total_recalls,
            next_mem_seq: self.next_mem_seq,
            affective_state: self.affective_state.clone(),
            open_threads: self.open_threads.clone(),
            isolation_tier,
            isolation_reason,
        }
    }

    pub(crate) fn from_persisted(p: PersistedCharacterSilo) -> Self {
        let mut lumi_store = MemoryStore::new();
        lumi_store.restore_memories(p.lumi_entries);
        let mut hysteresis = TacticalContextHysteresis::new(2_048);
        for m in p.memories.iter().filter(|m| m.pinned).take(4) {
            let _ = hysteresis.push_and_maybe_fold(m.created_tick, m.content.clone(), true);
        }
        let mut chains = BTreeMap::new();
        for (k, v) in p.chains {
            let lane = match k.as_str() {
                "public_witnessed" => CharacterMemoryLane::PublicWitnessed,
                "private_whisper" => CharacterMemoryLane::PrivateWhisper,
                "inner_monologue" => CharacterMemoryLane::InnerMonologue,
                _ => CharacterMemoryLane::EpisodicVault,
            };
            chains.insert(lane, v);
        }
        let soul_profile = p.soul_profile.unwrap_or_else(|| {
            let axioms = vec![format!("Identity: {}", p.display_name)];
            let hash = compute_soul_integrity_hash(&axioms);
            SoulProfile {
                id: p.persona_id.clone(),
                name: p.display_name.clone(),
                archetype: "Inhabitant".to_string(),
                alignment: "Peaceful Inhabitant".to_string(),
                axioms,
                traits: BTreeMap::new(),
                directives: Vec::new(),
                integrity_hash: hash,
            }
        });
        let mut arena = ArenaAllocator::default();
        for m in &p.memories {
            let _ = arena.allocate_node(m.created_tick as u32, m.content.len() as u32);
        }
        Self {
            persona_id: p.persona_id,
            display_name: p.display_name,
            hero_id: if p.hero_id.is_empty() {
                "elsword".to_string()
            } else {
                p.hero_id
            },
            model_id: p.model_id,
            soul_profile,
            lumi_store,
            arena,
            loop_breaker: ToolLoopBreaker::default(),
            hysteresis,
            memories: p.memories,
            seen_chat_seqs: p.seen_chat_seqs.into_iter().collect(),
            high_water_chat_seq: p.high_water_chat_seq,
            chains,
            firewall_blocks: p.firewall_blocks,
            firewall_scrubs: p.firewall_scrubs,
            secrets_redacted: p.secrets_redacted,
            last_chronicle_epoch: p.last_chronicle_epoch,
            consolidations: p.consolidations,
            total_recalls: p.total_recalls,
            next_mem_seq: p.next_mem_seq.max(1),
            affective_state: p.affective_state,
            open_threads: p.open_threads,
        }
    }
}

pub(crate) struct PoolInner {
    pub silos: BTreeMap<String, CharacterSilo>,
    pub lru: VecDeque<String>,
    pub max_silos: usize,
}

impl PoolInner {
    pub(crate) fn touch_lru(&mut self, persona_id: &str) {
        self.lru.retain(|id| id != persona_id);
        self.lru.push_back(persona_id.to_string());
        while self.silos.len() > self.max_silos {
            if let Some(evicted) = self.lru.pop_front() {
                self.silos.remove(&evicted);
            } else {
                break;
            }
        }
    }

    pub(crate) fn get_or_create_mut(&mut self, persona: &AgentPersona) -> &mut CharacterSilo {
        let id = persona.persona_id.clone();
        if !self.silos.contains_key(&id) {
            self.silos
                .insert(id.clone(), CharacterSilo::new_from_persona(persona));
        } else if let Some(existing) = self.silos.get_mut(&id) {
            existing.display_name = persona.display_name.clone();
            existing.model_id = persona.model_id.clone();
        }
        self.touch_lru(&id);
        self.silos
            .entry(id)
            .or_insert_with(|| CharacterSilo::new_from_persona(persona))
    }

    pub(crate) fn to_snapshot_with_containment(
        &self,
        mut containment_lookup: impl FnMut(&str) -> (PersonaIsolationTier, Option<String>),
    ) -> PersistedSiloPoolSnapshot {
        PersistedSiloPoolSnapshot {
            version: 3,
            silos: self
                .silos
                .values()
                .map(|s| {
                    let (tier, reason) = containment_lookup(&s.persona_id);
                    s.to_persisted(tier, reason)
                })
                .collect(),
        }
    }

    pub(crate) fn load_snapshot(
        &mut self,
        snap: PersistedSiloPoolSnapshot,
    ) -> Vec<(String, PersonaIsolationTier, Option<String>)> {
        self.silos.clear();
        self.lru.clear();
        let mut restored_tiers = Vec::with_capacity(snap.silos.len());
        for ps in snap.silos {
            let id = ps.persona_id.clone();
            let tier = ps.isolation_tier;
            let reason = ps.isolation_reason.clone();
            self.silos.insert(id.clone(), CharacterSilo::from_persisted(ps));
            self.lru.push_back(id.clone());
            restored_tiers.push((id, tier, reason));
        }
        restored_tiers
    }
}

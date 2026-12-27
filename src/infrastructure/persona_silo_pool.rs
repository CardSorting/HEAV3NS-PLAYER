// [LAYER: INFRASTRUCTURE]
//! Hermetic Per-Character Cognitive Silo Pool (`PersonaSiloPool`, `< 560` lines, Tier-1 clean):
//!   - Bounded LRU per-character isolation (`BotRuntimePool` `G1`/`G175`, zero cross-persona telepathy)
//!   - Per-character `SoulProfile` FNV-1a integrity vault + `LUMI-MEMORY/1` + 4-Breakpoint KV window
//!   - `TITAN-FIREWALL` + `DeterministicSecretRedactor` + `PaddedRoomManager` 5-Tier Ladder (`G69`)
//!   - 8-Shard `GLXB` v2 Compressed `PersonaContextPool` (`G119`–`G126`, zero long-session amnesia!)
//!   - Binary JSONB durability (`meow_joy::plumbing::jsonb`, `0` plain `.json`, `.corrupt.<ts>` quarantine).

use crate::domain::chronicle_types::{SiloDrBackupRecord, SiloDrScrubReport};
use crate::domain::errors::PlayerError;
use crate::domain::harness_types::RoleplayDirective;
use crate::domain::interfaces::IPersonaSiloPool;
use crate::domain::observation_types::WorldObservation;
use crate::domain::persona_types::{AgentPersona, ChatChannelKind};
use crate::domain::silo_types::{
    CharacterMemoryLane, CharacterMemoryRecord, CharacterMemoryTier, ContextPoolQueryHit,
    ContextPoolSweepReport, MemoryRecallPacket, PersonaContextPoolSummary, PersonaIsolationTier,
    PersonaSiloSummary, SiloConsolidationReport, SiloContainmentStatus, SiloIsolationAuditReport,
};
use crate::infrastructure::character_silo_state::{
    from_micro_tier, model_context_budget_for, to_micro_tier, CharacterSilo,
    PersistedSiloPoolSnapshot, PoolInner, MAX_ACTIVE_SILOS,
};
use crate::infrastructure::persona_context_pool::PersonaContextPool;
use crate::infrastructure::silo_dr_vault::SiloDrVault;
use crate::infrastructure::silo_pool_support::{
    build_lumi_memory_envelope, build_turn_recall_query, classify_chat_memory_channel,
    detect_cross_silo_monologue_leaks, format_turn_relationship_note,
    read_jsonb_with_bak_self_heal, write_atomic_jsonb_with_bak,
};
use crate::plumbing::silo_memory_math::{
    compute_event_salience, inspect_and_sanitize_memory_text, memory_tokens,
};
use heav3ns_micro::core::padded_room_manager::PaddedRoomManager;
use heav3ns_micro::domain::compaction::CONTEXT_CHECKPOINT_PREFIX;
use heav3ns_micro::domain::types::sandbox_container_types::IsolationTier;
use heav3ns_micro::plumbing::titan_firewall::TitanThreatCategory;
use meow_joy::plumbing::jsonb::{decode_jsonb_or_json, encode_jsonb_document};
use parking_lot::Mutex;
use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

const AUTO_CONSOLIDATE_THRESHOLD: usize = 42;
const SILO_SNAPSHOT_FILENAME: &str = "persona_silos.jsonb";

/// Multi-character cognitive silo pool uniting `SoulProfile`, `PaddedRoomManager` containment,
/// `GLXB` v2 sharded context pools, `LUMI-MEMORY/1`, SHA-256 hash-chained lanes, and JSONB persistence.
pub struct PersonaSiloPool {
    inner: Mutex<PoolInner>,
    context_pool: PersonaContextPool,
    padded_rooms: PaddedRoomManager,
    dr_vault: SiloDrVault,
    store_path: Option<PathBuf>,
}

impl PersonaSiloPool {
    pub fn in_memory() -> Self {
        Self {
            inner: Mutex::new(PoolInner { silos: BTreeMap::new(), lru: VecDeque::new(), max_silos: MAX_ACTIVE_SILOS }),
            context_pool: PersonaContextPool::in_memory(),
            padded_rooms: PaddedRoomManager::new(),
            dr_vault: SiloDrVault::in_memory(),
            store_path: None,
        }
    }

    pub fn open_persistent(data_dir: impl AsRef<Path>) -> Result<Self, PlayerError> {
        let dir = data_dir.as_ref().join("silos");
        fs::create_dir_all(&dir).map_err(|e| PlayerError::StorageIo(format!("create silos dir failed: {e}")))?;
        let path = dir.join(SILO_SNAPSHOT_FILENAME);
        let pool = Self {
            inner: Mutex::new(PoolInner { silos: BTreeMap::new(), lru: VecDeque::new(), max_silos: MAX_ACTIVE_SILOS }),
            context_pool: PersonaContextPool::open_persistent(&data_dir)?,
            padded_rooms: PaddedRoomManager::new(),
            dr_vault: SiloDrVault::open_persistent(&data_dir)?,
            store_path: Some(path.clone()),
        };
        if let Some(snap) = read_jsonb_with_bak_self_heal::<PersistedSiloPoolSnapshot>(&path) {
            pool.apply_loaded_snapshot(snap);
        }
        Ok(pool)
    }

    fn apply_loaded_snapshot(&self, snap: PersistedSiloPoolSnapshot) -> usize {
        let restored = self.inner.lock().load_snapshot(snap);
        for (pid, tier, reason) in &restored {
            let _ = self.padded_rooms.ensure_policy(pid);
            if *tier > PersonaIsolationTier::Nominal {
                let note = reason
                    .as_deref()
                    .unwrap_or("Restored persisted containment tier");
                let _ = self
                    .padded_rooms
                    .escalate_to(pid, to_micro_tier(*tier), note, None, None);
            }
        }
        restored.len()
    }

    fn capture_snapshot(&self) -> PersistedSiloPoolSnapshot {
        let guard = self.inner.lock();
        guard.to_snapshot_with_containment(|pid| {
            let pol = self.padded_rooms.ensure_policy(pid);
            (from_micro_tier(pol.tier), pol.isolation_reason)
        })
    }

    fn build_containment_status(
        &self,
        persona_id: &str,
        tier: IsolationTier,
        reason: Option<String>,
        escalated: bool,
    ) -> SiloContainmentStatus {
        let mapped = from_micro_tier(tier);
        let fw_blocks = self
            .inner
            .lock()
            .silos
            .get(persona_id)
            .map(|s| s.firewall_blocks)
            .unwrap_or(0);
        SiloContainmentStatus {
            persona_id: persona_id.to_string(),
            tier: mapped,
            total_escalations: u64::from(escalated && mapped > PersonaIsolationTier::Nominal),
            firewall_blocks: fw_blocks,
            last_violation_reason: reason,
            blocks_live_speech: mapped.blocks_live_speech(),
        }
    }

    fn escalate_on_firewall_block(&self, persona_id: &str, blocks: u64, reason: &str) {
        let min_tier = if blocks >= 3 {
            IsolationTier::Quarantined
        } else if blocks == 2 {
            IsolationTier::Restricted
        } else {
            IsolationTier::Monitored
        };
        let _ = self.padded_rooms.escalate_to(
            persona_id,
            min_tier,
            reason,
            Some("Inspect silo audit and release quarantine once verified."),
            Some(TitanThreatCategory::PromptInjectionOrDelimiterEscape),
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn guarded_write_inner(
        &self,
        silo: &mut CharacterSilo,
        tier: CharacterMemoryTier,
        lane: CharacterMemoryLane,
        key: &str,
        raw_content: &str,
        subject_persona: Option<&str>,
        world_key: &str,
        tick: u64,
        salience: f32,
    ) -> Result<CharacterMemoryRecord, PlayerError> {
        let pid = silo.persona_id.clone();
        if from_micro_tier(self.padded_rooms.current_tier(&pid)) == PersonaIsolationTier::Frozen {
            return Err(PlayerError::PostureDenied(format!(
                "SILO_FROZEN: Persona '{pid}' is in Frozen containment; memory write denied."
            )));
        }

        let insp = inspect_and_sanitize_memory_text(raw_content);
        if insp.blocked {
            silo.firewall_blocks = silo.firewall_blocks.saturating_add(1);
            let reason = insp.threat_reason.unwrap_or_else(|| "injection".to_string());
            self.escalate_on_firewall_block(&pid, silo.firewall_blocks, &reason);
            return Err(PlayerError::Validation(format!(
                "TITAN_FIREWALL_SILO_BLOCK: rejected unsafe memory write for '{pid}' ({reason})"
            )));
        }
        if insp.scrubbed {
            silo.firewall_scrubs = silo.firewall_scrubs.saturating_add(1);
        }
        if insp.secret_redacted {
            silo.secrets_redacted = silo.secrets_redacted.saturating_add(1);
        }
        if insp.sanitized_text.is_empty() {
            return Err(PlayerError::Validation(
                "Memory content is empty after sanitization".into(),
            ));
        }

        let pinned = matches!(tier, CharacterMemoryTier::CoreIdentity);
        let rec = silo.append_memory_unchecked(
            tier,
            lane,
            key,
            &insp.sanitized_text,
            subject_persona,
            world_key,
            tick,
            salience,
            pinned,
        );
        if silo.memories.len() >= AUTO_CONSOLIDATE_THRESHOLD {
            let (_, maybe_arch) = silo.consolidate_with_archive_payload(tick);
            if let Some((batch_id, heading, body)) = maybe_arch {
                let _ = self.context_pool.ingest_batch(
                    &pid,
                    &batch_id,
                    "episodic_consolidation",
                    &heading,
                    &body,
                    false,
                    None,
                );
            }
        }
        Ok(rec)
    }
}

impl IPersonaSiloPool for PersonaSiloPool {
    fn ensure_silo(&self, persona: &AgentPersona) {
        let _ = self.padded_rooms.ensure_policy(&persona.persona_id);
        let mut guard = self.inner.lock();
        let _ = guard.get_or_create_mut(persona);
    }

    fn ingest_observation(&self, persona: &AgentPersona, obs: &WorldObservation) -> usize {
        let _ = self.padded_rooms.ensure_policy(&persona.persona_id);
        let mut guard = self.inner.lock();
        let silo = guard.get_or_create_mut(persona);
        let mut ingested = 0usize;

        for msg in &obs.recent_chat {
            if msg.channel == ChatChannelKind::PrivateWhisper {
                let is_sender = msg.speaker_id == persona.persona_id;
                let is_recipient = msg
                    .recipient_name
                    .as_deref()
                    .map(|r| r.eq_ignore_ascii_case(&persona.display_name))
                    .unwrap_or(false);
                if !is_sender && !is_recipient {
                    continue;
                }
            }
            if !silo.mark_chat_seq_seen(msg.seq) {
                continue;
            }
            let lower_first = persona
                .display_name
                .split_whitespace()
                .next()
                .unwrap_or(&persona.display_name)
                .to_ascii_lowercase();
            let directly_addressed = msg
                .recipient_name
                .as_deref()
                .map(|r| r.eq_ignore_ascii_case(&persona.display_name))
                .unwrap_or(false)
                || (!lower_first.is_empty() && msg.text.to_ascii_lowercase().contains(&lower_first));
            let partner_affinity = obs
                .inhabitants
                .iter()
                .find(|i| i.id == msg.speaker_id || i.display_name.eq_ignore_ascii_case(&msg.speaker_name))
                .map(|i| i.affinity_toward_self)
                .unwrap_or(0.0);
            silo.apply_witnessed_affect_and_threads(
                &msg.speaker_name,
                &msg.emotion,
                &msg.text,
                msg.channel == ChatChannelKind::PrivateWhisper,
                matches!(msg.channel, ChatChannelKind::FateDice | ChatChannelKind::StoryChoice),
                directly_addressed,
                partner_affinity,
                obs.tick,
            );

            let trigger_hit = persona.speech_register.social_triggers.iter().any(|trig| {
                memory_tokens(trig)
                    .intersection(&memory_tokens(&msg.text))
                    .next()
                    .is_some()
            });
            let (tier, lane, base_sal) = classify_chat_memory_channel(msg.channel);
            let sal = compute_event_salience(
                base_sal,
                msg.channel == ChatChannelKind::PrivateWhisper,
                matches!(
                    msg.channel,
                    ChatChannelKind::FateDice | ChatChannelKind::StoryChoice
                ),
                msg.novelty_score,
                trigger_hit,
            );
            let formatted = format!("{} ({}): {}", msg.speaker_name, msg.emotion, msg.text);
            let key = format!("obs:{}:seq{}", obs.world_key, msg.seq);
            let subject = if msg.speaker_id == persona.persona_id {
                msg.recipient_name.as_deref()
            } else {
                Some(msg.speaker_name.as_str())
            };
            if self
                .guarded_write_inner(
                    silo,
                    tier,
                    lane,
                    &key,
                    &formatted,
                    subject,
                    &obs.world_key,
                    obs.tick,
                    sal,
                )
                .is_ok()
            {
                ingested += 1;
            }
        }
        ingested
    }

    fn record_turn_outcome(
        &self,
        persona: &AgentPersona,
        obs: &WorldObservation,
        directive: &RoleplayDirective,
    ) {
        let mut guard = self.inner.lock();
        let silo = guard.get_or_create_mut(persona);

        if !directive.internal_thought.trim().is_empty() {
            let _ = self.guarded_write_inner(
                silo,
                CharacterMemoryTier::InnerMonologue,
                CharacterMemoryLane::InnerMonologue,
                &format!("thought:t{}", obs.tick),
                &directive.internal_thought,
                directive.approach_target.as_deref(),
                &obs.world_key,
                obs.tick,
                0.62,
            );
        }

        if let Some(partner) = directive
            .approach_target
            .as_ref()
            .or(directive.whisper_to.as_ref())
        {
            let note = format_turn_relationship_note(partner, directive);
            let _ = self.guarded_write_inner(
                silo,
                CharacterMemoryTier::RelationshipImpression,
                CharacterMemoryLane::EpisodicVault,
                &format!("rel:{}:t{}", partner.to_ascii_lowercase(), obs.tick),
                &note,
                Some(partner.as_str()),
                &obs.world_key,
                obs.tick,
                0.66,
            );
        }

        let snippet: String = directive
            .say
            .as_deref()
            .or(directive.whisper_text.as_deref())
            .or(directive.emote_action.as_deref())
            .unwrap_or(&directive.internal_thought)
            .chars()
            .take(80)
            .collect();
        let is_quiet_rest = matches!(
            directive.stance,
            crate::domain::harness_types::SocialStance::QuietListen
                | crate::domain::harness_types::SocialStance::IdleObserve
        );
        silo.apply_spoken_affect_and_threads(
            &snippet,
            directive.whisper_text.is_some(),
            is_quiet_rest,
        );
        let fold = silo.hysteresis.push_and_maybe_fold(
            obs.tick,
            format!(
                "{}@{}:{:?}/{} '{}'",
                persona.display_name, obs.world_key, directive.stance, directive.emotion, snippet
            ),
            false,
        );
        if fold.folded {
            let ckpt_body = format!(
                "{CONTEXT_CHECKPOINT_PREFIX}\n{}",
                silo.hysteresis.render_stable_context()
            );
            let batch_id = format!("kvfold:{}:{}", persona.persona_id, silo.hysteresis.fold_count());
            let _ = self.context_pool.ingest_batch(
                &persona.persona_id,
                &batch_id,
                "rolling_checkpoint",
                &format!("Auto-Rolled KV Fold #{} (tick {})", silo.hysteresis.fold_count(), obs.tick),
                &ckpt_body,
                true,
                None,
            );
        }
    }

    fn write_memory(
        &self,
        persona_id: &str,
        tier: CharacterMemoryTier,
        lane: CharacterMemoryLane,
        key: &str,
        content: &str,
        subject_persona: Option<&str>,
        world_key: &str,
        tick: u64,
        salience: f32,
    ) -> Result<CharacterMemoryRecord, PlayerError> {
        let mut guard = self.inner.lock();
        let silo = guard.silos.get_mut(persona_id).ok_or_else(|| {
            PlayerError::PersonaNotFound(format!("Cognitive silo '{persona_id}' not found"))
        })?;
        self.guarded_write_inner(
            silo,
            tier,
            lane,
            key,
            content,
            subject_persona,
            world_key,
            tick,
            salience,
        )
    }

    fn recall_for_turn(
        &self,
        persona: &AgentPersona,
        obs: &WorldObservation,
        max_items: usize,
    ) -> MemoryRecallPacket {
        let mut guard = self.inner.lock();
        let silo = guard.get_or_create_mut(persona);

        let (ctx_str, nearby_names) = build_turn_recall_query(obs);
        let recalled = silo.recall_subjective_memories(
            &ctx_str,
            &nearby_names,
            &obs.world_key,
            obs.tick,
            max_items,
        );
        let working_kv = silo.hysteresis.render_stable_context();
        let fw_blocks = silo.firewall_blocks;
        let soul_hash = silo.soul_profile.integrity_hash.clone();
        let affective_state = silo.affective_state.clone();
        let open_threads: Vec<_> = silo.open_threads.iter().filter(|t| !t.resolved).cloned().collect();
        drop(guard);

        let archive_hits = self
            .context_pool
            .query_pool(&persona.persona_id, &ctx_str, 3)
            .unwrap_or_default();
        let lumi_envelope = build_lumi_memory_envelope(
            &persona.persona_id,
            &soul_hash,
            &recalled,
            &archive_hits,
        );

        MemoryRecallPacket {
            persona_id: persona.persona_id.clone(),
            isolation_tier: from_micro_tier(self.padded_rooms.current_tier(&persona.persona_id)),
            recall_hits: recalled.len(),
            recalled_memories: recalled,
            archive_hits,
            lumi_memory_envelope: lumi_envelope,
            working_kv_context: working_kv,
            affective_state,
            open_threads,
            firewall_blocks_total: fw_blocks,
        }
    }

    fn consolidate_silo(
        &self,
        persona_id: &str,
        current_tick: u64,
    ) -> Result<SiloConsolidationReport, PlayerError> {
        let (report, maybe_arch) = {
            let mut guard = self.inner.lock();
            let silo = guard.silos.get_mut(persona_id).ok_or_else(|| {
                PlayerError::PersonaNotFound(format!("Cognitive silo '{persona_id}' not found"))
            })?;
            silo.consolidate_with_archive_payload(current_tick)
        };
        if let Some((batch_id, heading, body)) = maybe_arch {
            let _ = self.context_pool.ingest_batch(
                persona_id,
                &batch_id,
                "episodic_consolidation",
                &heading,
                &body,
                false,
                None,
            )?;
        }
        Ok(report)
    }

    fn list_silos(&self) -> Vec<PersonaSiloSummary> {
        self.inner
            .lock()
            .silos
            .values()
            .map(|s| {
                s.summary(
                    from_micro_tier(self.padded_rooms.current_tier(&s.persona_id)),
                    self.context_pool.verify_and_summarize(&s.persona_id),
                )
            })
            .collect()
    }

    fn inspect_silo(
        &self,
        persona_id: &str,
    ) -> Result<(PersonaSiloSummary, Vec<CharacterMemoryRecord>), PlayerError> {
        let guard = self.inner.lock();
        let silo = guard.silos.get(persona_id).ok_or_else(|| {
            PlayerError::PersonaNotFound(format!("Cognitive silo '{persona_id}' not found"))
        })?;
        Ok((
            silo.summary(
                from_micro_tier(self.padded_rooms.current_tier(persona_id)),
                self.context_pool.verify_and_summarize(persona_id),
            ),
            silo.memories.clone(),
        ))
    }

    fn verify_all_silos(&self) -> SiloIsolationAuditReport {
        let guard = self.inner.lock();
        let mut per_silo = Vec::with_capacity(guard.silos.len());
        let mut violations = Vec::new();
        let mut all_verified = true;
        let mut all_pools_ok = true;
        let mut all_souls_ok = true;
        let mut total_blocks = 0u64;
        let mut total_redacted = 0u64;
        let mut total_mems = 0usize;
        let mut total_batches = 0usize;

        for silo in guard.silos.values() {
            let (ok, errs) = silo.verify_chains();
            if !ok {
                all_verified = false;
                violations.extend(errs);
            }
            if !silo.verify_soul_integrity() {
                all_souls_ok = false;
            }
            let tier = from_micro_tier(self.padded_rooms.current_tier(&silo.persona_id));
            let pool_sum = self.context_pool.verify_and_summarize(&silo.persona_id);
            if !pool_sum.shards_sha256_verified {
                all_pools_ok = false;
                violations.push(format!("GLXB_SHARD_INTEGRITY_FAILED: persona '{}'", silo.persona_id));
            }
            total_batches = total_batches.saturating_add(pool_sum.total_batches);
            let sum = silo.summary(tier, pool_sum);
            total_blocks = total_blocks.saturating_add(sum.firewall_blocks);
            total_redacted = total_redacted.saturating_add(sum.secrets_redacted);
            total_mems = total_mems.saturating_add(sum.total_memories);
            per_silo.push(sum);
        }

        let mem_refs: Vec<(&str, &[CharacterMemoryRecord])> = guard
            .silos
            .values()
            .map(|s| (s.persona_id.as_str(), s.memories.as_slice()))
            .collect();
        let leaks = detect_cross_silo_monologue_leaks(&mem_refs);
        let zero_leakage = leaks.is_empty();
        violations.extend(leaks);

        SiloIsolationAuditReport {
            total_silos: per_silo.len(),
            all_chains_verified: all_verified,
            all_shard_pools_verified: all_pools_ok,
            all_souls_verified: all_souls_ok,
            zero_cross_persona_leakage: zero_leakage,
            total_firewall_blocks: total_blocks,
            total_secrets_redacted: total_redacted,
            total_memories_across_silos: total_mems,
            total_archive_batches: total_batches,
            per_silo,
            violations,
        }
    }

    fn query_context_pool(
        &self,
        persona_id: &str,
        query: &str,
        limit: usize,
    ) -> Result<Vec<ContextPoolQueryHit>, PlayerError> {
        self.context_pool.query_pool(persona_id, query, limit)
    }

    fn context_pool_summary(
        &self,
        persona_id: &str,
    ) -> Result<PersonaContextPoolSummary, PlayerError> {
        Ok(self.context_pool.verify_and_summarize(persona_id))
    }

    fn sweep_context_pool(
        &self,
        persona_id: &str,
        max_age_ms: u64,
        max_batches: usize,
        max_bytes: usize,
    ) -> Result<ContextPoolSweepReport, PlayerError> {
        self.context_pool
            .sweep_pool(persona_id, max_age_ms, max_batches, max_bytes)
    }

    fn quarantine_silo(
        &self,
        persona_id: &str,
        min_tier: PersonaIsolationTier,
        reason: &str,
    ) -> Result<SiloContainmentStatus, PlayerError> {
        let (_, new_tier, pol) = self.padded_rooms.escalate_to(
            persona_id,
            to_micro_tier(min_tier),
            reason,
            Some("Release via operator cause_of_action after review."),
            None,
        );
        Ok(self.build_containment_status(persona_id, new_tier, pol.isolation_reason, true))
    }

    fn release_silo_quarantine(
        &self,
        persona_id: &str,
        operator_note: &str,
    ) -> Result<SiloContainmentStatus, PlayerError> {
        let pol = self
            .padded_rooms
            .release_quarantine(persona_id, IsolationTier::Monitored, operator_note)
            .map_err(PlayerError::Validation)?;
        Ok(self.build_containment_status(persona_id, pol.tier, pol.isolation_reason, false))
    }

    fn containment_status(
        &self,
        persona_id: &str,
    ) -> Result<SiloContainmentStatus, PlayerError> {
        let pol = self.padded_rooms.ensure_policy(persona_id);
        Ok(self.build_containment_status(persona_id, pol.tier, pol.isolation_reason, true))
    }

    fn ingest_phase_checkpoint(
        &self,
        persona_id: &str,
        phase_id: &str,
        checkpoint_id: &str,
        summary_text: &str,
        tick: u64,
    ) {
        let body = format!(
            "{CONTEXT_CHECKPOINT_PREFIX}\nphase={phase_id} ckpt={checkpoint_id}\n{summary_text}"
        );
        let _ = self.context_pool.ingest_batch(
            persona_id,
            checkpoint_id,
            "narrative_phase_checkpoint",
            &format!("Auto-Rolled Phase {phase_id} Checkpoint (tick {tick})"),
            &body,
            true,
            None,
        );
    }

    fn check_persona_loop_signature(&self, persona_id: &str, signature: &str) -> bool {
        self.inner
            .lock()
            .silos
            .get_mut(persona_id)
            .map(|s| s.check_loop_signature(signature))
            .unwrap_or(false)
    }

    fn chronicle_cursor(&self, persona_id: &str) -> u64 {
        self.inner
            .lock()
            .silos
            .get(persona_id)
            .map(|s| s.last_chronicle_epoch)
            .unwrap_or(0)
    }

    fn advance_chronicle_cursor(&self, persona_id: &str, new_epoch: u64) {
        if let Some(s) = self.inner.lock().silos.get_mut(persona_id) {
            s.last_chronicle_epoch = s.last_chronicle_epoch.max(new_epoch);
        }
    }

    fn model_input_token_budget(&self, persona_id: &str) -> usize {
        let model = self
            .inner
            .lock()
            .silos
            .get(persona_id)
            .map(|s| s.model_id.clone())
            .unwrap_or_default();
        model_context_budget_for(&model).available_input_tokens
    }

    fn initiative_signals(&self, persona_id: &str) -> (Vec<String>, f32) {
        self.inner
            .lock()
            .silos
            .get(persona_id)
            .map(|s| {
                let partners = s
                    .open_threads
                    .iter()
                    .filter(|t| !t.resolved)
                    .map(|t| t.partner_name.clone())
                    .collect();
                (partners, s.affective_state.social_energy)
            })
            .unwrap_or_else(|| (Vec::new(), 0.85))
    }

    fn create_dr_backup(&self, label: &str) -> Result<SiloDrBackupRecord, PlayerError> {
        let count = self.inner.lock().silos.len();
        let bytes = self.snapshot_all_silos_bytes()?;
        self.dr_vault.create_backup(label, count, &bytes)
    }

    fn scrub_dr_backups(&self) -> Result<SiloDrScrubReport, PlayerError> {
        self.dr_vault.scrub_backups()
    }

    fn recover_latest_dr_backup(&self) -> Result<(SiloDrBackupRecord, usize), PlayerError> {
        let (rec, bytes) = self.dr_vault.recover_latest_verified()?;
        let restored = self.restore_all_silos_bytes(&bytes)?;
        let _ = self.flush_to_disk();
        Ok((rec, restored))
    }

    fn total_kv_folds(&self) -> u64 {
        self.inner
            .lock()
            .silos
            .values()
            .map(|s| s.hysteresis.fold_count())
            .sum()
    }

    fn snapshot_all_silos_bytes(&self) -> Result<Vec<u8>, PlayerError> {
        let snap = self.capture_snapshot();
        encode_jsonb_document(&snap)
            .map(|(b, _)| b)
            .map_err(|e| PlayerError::StorageIo(format!("silo JSONB encode failed: {e}")))
    }

    fn restore_all_silos_bytes(&self, bytes: &[u8]) -> Result<usize, PlayerError> {
        let snap: PersistedSiloPoolSnapshot = decode_jsonb_or_json(bytes)
            .map_err(|e| PlayerError::WalCorruption(format!("silo JSONB decode failed: {e}")))?;
        Ok(self.apply_loaded_snapshot(snap))
    }

    fn flush_to_disk(&self) -> Result<usize, PlayerError> {
        let Some(ref path) = self.store_path else {
            return Ok(0);
        };
        let snap = self.capture_snapshot();
        write_atomic_jsonb_with_bak(path, &snap, "silo")
    }
}

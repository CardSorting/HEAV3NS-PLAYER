// [LAYER: INFRASTRUCTURE]
//! Per-Character Bounded, Swept, Compressed `GLXB` v2 JSONB 8-Shard Context Pool
//! (`PersonaContextPool` — full parity with `HEAV3NS-MICRO` `BotContextPoolStore` `G119`–`G126`):
//!   - Deterministic FNV-1a sharding across 8 `GLXB` v2 winner-take-all zlib-compressed shards
//!   - Binary-only `manifest.jsonb` (`meow_joy::plumbing::jsonb`, `0` plain `.json` on disk!)
//!   - SHA-256 verification on every shard read & audit (`verify_persona_shards`)
//!   - Critical anchor extraction (`extract_critical_anchors`) & token-overlap archive recall
//!   - Bounded TTL + batch-count + byte-budget sweeping (`sweep_persona_pool`).

use crate::domain::errors::PlayerError;
use crate::domain::silo_types::{
    ContextPoolQueryHit, ContextPoolSweepReport, PersonaContextPoolSummary,
};
use crate::plumbing::crc32::{now_ms, sha256_hex};
use crate::plumbing::silo_memory_math::memory_tokens;
use heav3ns_micro::domain::types::context_pool_types::{
    BotContextPoolManifest, ContextPoolBatchRecord, ContextPoolShardDescriptor,
    DEFAULT_CONTEXT_BATCH_TTL_MS, DEFAULT_SHARDS_PER_BOT_POOL,
};
use heav3ns_micro::plumbing::jsonb_shard::{
    decode_jsonb_shard, encode_compressed_jsonb_shard, shard_index_for_batch_id,
};
use heav3ns_micro::plumbing::prompt_compressor::extract_critical_anchors;
use heav3ns_micro::plumbing::text_tokens::estimate_text_tokens;
use meow_joy::plumbing::jsonb::{decode_jsonb_or_json, encode_jsonb_document};
use parking_lot::Mutex;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const MANIFEST_BIN_FILENAME: &str = "manifest.jsonb";

fn sanitize_slug(raw: &str) -> String {
    let clean: String = raw
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .take(64)
        .collect();
    let trimmed = clean.trim_matches(|c| c == '-' || c == '_').to_string();
    if trimmed.is_empty() {
        "persona_default".to_string()
    } else {
        trimmed
    }
}

fn shard_filename(shard_id: usize) -> String {
    format!("shard_{shard_id:04}.jsonb")
}

/// Manages per-character compressed `GLXB` v2 sharded JSONB archives on disk (or in-memory fallback).
pub struct PersonaContextPool {
    root: Option<PathBuf>,
    shard_count: usize,
    mem_shards: Mutex<BTreeMap<String, BTreeMap<usize, Vec<u8>>>>,
    mem_manifests: Mutex<BTreeMap<String, BotContextPoolManifest>>,
    io_lock: Mutex<()>,
}

impl PersonaContextPool {
    pub fn in_memory() -> Self {
        Self {
            root: None,
            shard_count: DEFAULT_SHARDS_PER_BOT_POOL,
            mem_shards: Mutex::new(BTreeMap::new()),
            mem_manifests: Mutex::new(BTreeMap::new()),
            io_lock: Mutex::new(()),
        }
    }

    pub fn open_persistent(data_dir: impl AsRef<Path>) -> Result<Self, PlayerError> {
        let pool_root = data_dir.as_ref().join("silos").join("context_pools");
        fs::create_dir_all(&pool_root)
            .map_err(|e| PlayerError::StorageIo(format!("create context_pools dir failed: {e}")))?;
        Ok(Self {
            root: Some(pool_root),
            shard_count: DEFAULT_SHARDS_PER_BOT_POOL,
            mem_shards: Mutex::new(BTreeMap::new()),
            mem_manifests: Mutex::new(BTreeMap::new()),
            io_lock: Mutex::new(()),
        })
    }

    fn write_atomic(dest: &Path, bytes: &[u8]) -> Result<(), PlayerError> {
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| PlayerError::StorageIo(format!("create shard parent failed: {e}")))?;
        }
        let tmp = dest.with_extension(format!("jsonb.tmp.{}", now_ms()));
        fs::write(&tmp, bytes)
            .map_err(|e| PlayerError::StorageIo(format!("write shard tmp failed: {e}")))?;
        fs::rename(&tmp, dest)
            .map_err(|e| PlayerError::StorageIo(format!("rename shard failed: {e}")))?;
        Ok(())
    }

    fn load_manifest_locked(&self, slug: &str) -> BotContextPoolManifest {
        if let Some(ref root) = self.root {
            let path = root.join(slug).join(MANIFEST_BIN_FILENAME);
            if let Ok(bytes) = fs::read(&path) {
                if let Ok(m) = decode_jsonb_or_json::<BotContextPoolManifest>(&bytes) {
                    return m;
                }
            }
        } else if let Some(m) = self.mem_manifests.lock().get(slug).cloned() {
            return m;
        }
        BotContextPoolManifest::empty_for_bot(slug, self.shard_count, now_ms())
    }

    fn save_manifest_locked(
        &self,
        slug: &str,
        manifest: &BotContextPoolManifest,
    ) -> Result<(), PlayerError> {
        if let Some(ref root) = self.root {
            let (bytes, _) = encode_jsonb_document(manifest)
                .map_err(|e| PlayerError::StorageIo(format!("manifest jsonb encode: {e}")))?;
            let path = root.join(slug).join(MANIFEST_BIN_FILENAME);
            Self::write_atomic(&path, &bytes)?;
        } else {
            self.mem_manifests
                .lock()
                .insert(slug.to_string(), manifest.clone());
        }
        Ok(())
    }

    fn read_verified_shard_locked(
        &self,
        slug: &str,
        desc: &ContextPoolShardDescriptor,
    ) -> Result<Vec<ContextPoolBatchRecord>, PlayerError> {
        let bytes = if let Some(ref root) = self.root {
            let path = root.join(slug).join(&desc.filename);
            fs::read(&path).map_err(|e| {
                PlayerError::StorageIo(format!(
                    "CONTEXT_POOL_SHARD_MISSING '{slug}/{}': {e}",
                    desc.filename
                ))
            })?
        } else {
            self.mem_shards
                .lock()
                .get(slug)
                .and_then(|m| m.get(&desc.shard_id))
                .cloned()
                .ok_or_else(|| {
                    PlayerError::StorageIo(format!(
                        "CONTEXT_POOL_MEM_SHARD_MISSING '{slug}/{}'",
                        desc.filename
                    ))
                })?
        };
        let actual_sha = sha256_hex(&bytes);
        if actual_sha != desc.sha256 {
            return Err(PlayerError::WalCorruption(format!(
                "CONTEXT_POOL_SHARD_CORRUPT '{slug}/{}': expected {} got {actual_sha}",
                desc.filename, desc.sha256
            )));
        }
        decode_jsonb_shard::<ContextPoolBatchRecord>(&bytes).map_err(PlayerError::WalCorruption)
    }

    fn write_shard_locked(
        &self,
        slug: &str,
        shard_id: usize,
        records: &[ContextPoolBatchRecord],
        now: u64,
    ) -> Result<ContextPoolShardDescriptor, PlayerError> {
        let (encoded, raw_len, compressed) =
            encode_compressed_jsonb_shard(records).map_err(PlayerError::StorageIo)?;
        let sha = sha256_hex(&encoded);
        let filename = shard_filename(shard_id);
        if let Some(ref root) = self.root {
            let path = root.join(slug).join(&filename);
            Self::write_atomic(&path, &encoded)?;
        } else {
            self.mem_shards
                .lock()
                .entry(slug.to_string())
                .or_default()
                .insert(shard_id, encoded.clone());
        }
        Ok(ContextPoolShardDescriptor {
            shard_id,
            filename,
            batch_count: records.len(),
            byte_size: encoded.len(),
            raw_byte_size: raw_len,
            compressed,
            sha256: sha,
            updated_at_ms: now,
        })
    }

    fn recompute_totals(manifest: &mut BotContextPoolManifest, pinned: usize, now: u64) {
        manifest.shards.sort_by_key(|s| s.shard_id);
        manifest.total_batches = manifest.shards.iter().map(|s| s.batch_count).sum();
        manifest.total_compressed_bytes = manifest.shards.iter().map(|s| s.byte_size).sum();
        manifest.total_raw_bytes = manifest.shards.iter().map(|s| s.raw_byte_size).sum();
        manifest.pinned_batches = pinned;
        manifest.updated_at_ms = now;
    }

    /// Compresses & ingests a rolled `LUMI-CONTEXT/1` or consolidated episodic batch into the
    /// character's deterministic FNV-1a `GLXB` v2 shard (`G119`–`G122`).
    #[allow(clippy::too_many_arguments)]
    pub fn ingest_batch(
        &self,
        persona_id: &str,
        batch_id: &str,
        kind: &str,
        heading: &str,
        content: &str,
        pinned: bool,
        ttl_ms: Option<u64>,
    ) -> Result<String, PlayerError> {
        let _guard = self.io_lock.lock();
        let slug = sanitize_slug(persona_id);
        let now = now_ms();
        let mut manifest = self.load_manifest_locked(&slug);
        let shard_id = shard_index_for_batch_id(batch_id, manifest.shard_count);

        let mut records = manifest
            .shards
            .iter()
            .find(|s| s.shard_id == shard_id)
            .map(|desc| self.read_verified_shard_locked(&slug, desc))
            .transpose()?
            .unwrap_or_default();

        let sha = sha256_hex(content.as_bytes());
        let anchors = extract_critical_anchors(content, 16);
        let rec = ContextPoolBatchRecord {
            batch_id: batch_id.to_string(),
            bot_id: persona_id.to_string(),
            mission_id: None,
            kind: kind.to_string(),
            heading: heading.to_string(),
            start_line: 1,
            end_line: content.lines().count().max(1),
            content: content.to_string(),
            anchors,
            sha256: sha.chars().take(16).collect(),
            token_estimate: estimate_text_tokens(content),
            pinned,
            created_at_ms: now,
            last_accessed_ms: now,
            ttl_ms: ttl_ms.unwrap_or(DEFAULT_CONTEXT_BATCH_TTL_MS),
        };
        records.retain(|r| r.batch_id != batch_id);
        records.push(rec);

        let desc = self.write_shard_locked(&slug, shard_id, &records, now)?;
        manifest.shards.retain(|s| s.shard_id != shard_id);
        manifest.shards.push(desc);

        // Count pinned across active shards
        let mut total_pinned = 0usize;
        for sd in &manifest.shards {
            if let Ok(recs) = self.read_verified_shard_locked(&slug, sd) {
                total_pinned += recs.iter().filter(|r| r.pinned).count();
            }
        }
        Self::recompute_totals(&mut manifest, total_pinned, now);
        self.save_manifest_locked(&slug, &manifest)?;
        Ok(batch_id.to_string())
    }

    /// Queries a character's compressed `GLXB` v2 shards by lexical + anchor relevance.
    pub fn query_pool(
        &self,
        persona_id: &str,
        query: &str,
        limit: usize,
    ) -> Result<Vec<ContextPoolQueryHit>, PlayerError> {
        let _guard = self.io_lock.lock();
        let slug = sanitize_slug(persona_id);
        let manifest = self.load_manifest_locked(&slug);
        let q_toks = memory_tokens(query);
        let mut hits = Vec::new();

        for desc in &manifest.shards {
            let records = self.read_verified_shard_locked(&slug, desc)?;
            for rec in records {
                let text_toks = memory_tokens(&format!(
                    "{} {} {}",
                    rec.heading,
                    rec.anchors.join(" "),
                    rec.content
                ));
                let overlap = if q_toks.is_empty() || text_toks.is_empty() {
                    if rec.pinned { 0.35 } else { 0.15 }
                } else {
                    let inter = q_toks.intersection(&text_toks).count() as f32;
                    (inter / (q_toks.len().min(text_toks.len()).max(1) as f32)).min(1.0)
                };
                let pin_bonus = if rec.pinned { 0.20 } else { 0.0 };
                let score = overlap + pin_bonus;
                if q_toks.is_empty() || overlap > 0.0 || rec.pinned {
                    hits.push(ContextPoolQueryHit {
                        batch_id: rec.batch_id,
                        kind: rec.kind,
                        heading: rec.heading,
                        content: rec.content,
                        anchors: rec.anchors,
                        sha256: rec.sha256,
                        pinned: rec.pinned,
                        score,
                    });
                }
            }
        }
        hits.sort_by(|a, b| b.score.total_cmp(&a.score));
        hits.truncate(limit.clamp(1, 24));
        Ok(hits)
    }

    /// Sweeps expired or over-budget unpinned batches while strictly protecting pinned checkpoints (`G124`).
    pub fn sweep_pool(
        &self,
        persona_id: &str,
        max_age_ms: u64,
        max_batches: usize,
        max_bytes: usize,
    ) -> Result<ContextPoolSweepReport, PlayerError> {
        let _guard = self.io_lock.lock();
        let slug = sanitize_slug(persona_id);
        let now = now_ms();
        let mut manifest = self.load_manifest_locked(&slug);
        let before = manifest.total_batches;

        let mut all_recs = Vec::new();
        for desc in &manifest.shards {
            all_recs.extend(self.read_verified_shard_locked(&slug, desc)?);
        }

        let mut evicted_expired = 0usize;
        let mut kept = Vec::with_capacity(all_recs.len());
        for rec in all_recs {
            let age = now.saturating_sub(rec.created_at_ms);
            let ttl_limit = max_age_ms.min(rec.ttl_ms);
            if !rec.pinned && ttl_limit > 0 && age > ttl_limit {
                evicted_expired += 1;
            } else {
                kept.push(rec);
            }
        }

        // Enforce batch & byte ceilings on unpinned records (oldest first)
        kept.sort_by_key(|r| (r.pinned, r.last_accessed_ms));
        let mut evicted_over = 0usize;
        while kept.len() > max_batches.max(1) {
            if let Some(pos) = kept.iter().position(|r| !r.pinned) {
                kept.remove(pos);
                evicted_over += 1;
            } else {
                break;
            }
        }
        let mut est_bytes: usize = kept.iter().map(|r| r.content.len()).sum();
        while est_bytes > max_bytes.max(1024) {
            if let Some(pos) = kept.iter().position(|r| !r.pinned) {
                est_bytes = est_bytes.saturating_sub(kept[pos].content.len());
                kept.remove(pos);
                evicted_over += 1;
            } else {
                break;
            }
        }

        // Re-shard cleanly across deterministic FNV-1a buckets
        let mut by_shard: BTreeMap<usize, Vec<ContextPoolBatchRecord>> = BTreeMap::new();
        let total_pinned = kept.iter().filter(|r| r.pinned).count();
        for rec in kept {
            let sid = shard_index_for_batch_id(&rec.batch_id, manifest.shard_count);
            by_shard.entry(sid).or_default().push(rec);
        }

        let mut new_shards = Vec::new();
        for (sid, recs) in by_shard {
            new_shards.push(self.write_shard_locked(&slug, sid, &recs, now)?);
        }
        manifest.shards = new_shards;
        manifest.total_evicted_batches = manifest
            .total_evicted_batches
            .saturating_add((evicted_expired + evicted_over) as u64);
        manifest.total_sweeps = manifest.total_sweeps.saturating_add(1);
        Self::recompute_totals(&mut manifest, total_pinned, now);
        self.save_manifest_locked(&slug, &manifest)?;

        Ok(ContextPoolSweepReport {
            persona_id: persona_id.to_string(),
            batches_before: before,
            batches_after: manifest.total_batches,
            evicted_expired,
            evicted_over_budget: evicted_over,
            bytes_after: manifest.total_compressed_bytes,
        })
    }

    /// Verifies SHA-256 digests of every shard belonging to `persona_id` and returns summary telemetry.
    pub fn verify_and_summarize(&self, persona_id: &str) -> PersonaContextPoolSummary {
        let _guard = self.io_lock.lock();
        let slug = sanitize_slug(persona_id);
        let manifest = self.load_manifest_locked(&slug);
        let mut all_ok = true;
        for desc in &manifest.shards {
            if self.read_verified_shard_locked(&slug, desc).is_err() {
                all_ok = false;
            }
        }
        let ratio = if manifest.total_raw_bytes > 0 {
            (manifest.total_compressed_bytes as f32) / (manifest.total_raw_bytes as f32)
        } else {
            1.0
        };
        PersonaContextPoolSummary {
            persona_id: persona_id.to_string(),
            shard_count: manifest.shard_count,
            active_shards: manifest.shards.len(),
            total_batches: manifest.total_batches,
            pinned_batches: manifest.pinned_batches,
            total_compressed_bytes: manifest.total_compressed_bytes,
            total_raw_bytes: manifest.total_raw_bytes,
            compression_ratio: (ratio * 100.0).round() / 100.0,
            total_evicted_batches: manifest.total_evicted_batches,
            total_sweeps: manifest.total_sweeps,
            shards_sha256_verified: all_ok,
        }
    }
}

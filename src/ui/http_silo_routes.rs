// [LAYER: UI]
//! Cognitive Silo, `GLXB` v2 Sharded Context Pool, 5-Tier Padded Room Containment, and
//! Auto-Rolling Narrative Phase HTTP Handlers (`< 240` lines, Tier-1 clean, 0 `.unwrap()`).

use crate::domain::silo_types::{
    CharacterMemoryLane, CharacterMemoryTier, PersonaIsolationTier,
};
use crate::ui::http_state::{map_err, ApiState};
use axum::extract::{Path as AxumPath, State};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize)]
pub struct WriteSiloMemoryPayload {
    pub key: String,
    pub content: String,
    #[serde(default = "default_mem_tier")]
    pub tier: CharacterMemoryTier,
    #[serde(default = "default_mem_lane")]
    pub lane: CharacterMemoryLane,
    #[serde(default)]
    pub subject_persona: Option<String>,
    #[serde(default = "default_world")]
    pub world_key: String,
    #[serde(default)]
    pub tick: u64,
    #[serde(default = "default_salience")]
    pub salience: f32,
}

fn default_mem_tier() -> CharacterMemoryTier {
    CharacterMemoryTier::Episodic
}
fn default_mem_lane() -> CharacterMemoryLane {
    CharacterMemoryLane::EpisodicVault
}
fn default_world() -> String {
    "ruben_village".to_string()
}
fn default_salience() -> f32 {
    0.72
}

#[derive(Debug, Deserialize)]
pub struct ConsolidateSiloPayload {
    #[serde(default)]
    pub current_tick: u64,
}

#[derive(Debug, Deserialize)]
pub struct QueryContextPoolPayload {
    #[serde(default)]
    pub query: String,
    #[serde(default = "default_pool_limit")]
    pub limit: usize,
}

fn default_pool_limit() -> usize {
    6
}

#[derive(Debug, Deserialize)]
pub struct SweepContextPoolPayload {
    #[serde(default = "default_max_age_ms")]
    pub max_age_ms: u64,
    #[serde(default = "default_max_batches")]
    pub max_batches: usize,
    #[serde(default = "default_max_bytes")]
    pub max_bytes: usize,
}

fn default_max_age_ms() -> u64 {
    24 * 3_600 * 1_000
}
fn default_max_batches() -> usize {
    128
}
fn default_max_bytes() -> usize {
    4 * 1024 * 1024
}

#[derive(Debug, Deserialize)]
pub struct QuarantineSiloPayload {
    #[serde(default = "default_quarantine_tier")]
    pub min_tier: PersonaIsolationTier,
    #[serde(default = "default_quarantine_reason")]
    pub reason: String,
}

fn default_quarantine_tier() -> PersonaIsolationTier {
    PersonaIsolationTier::Quarantined
}
fn default_quarantine_reason() -> String {
    "Operator quarantine review".to_string()
}

#[derive(Debug, Deserialize)]
pub struct ReleaseSiloPayload {
    pub cause_of_action: String,
}

#[derive(Debug, Deserialize)]
pub struct AdvancePhasePayload {
    #[serde(default = "default_gate_passed")]
    pub gate_passed: bool,
    #[serde(default)]
    pub evidence: String,
    #[serde(default)]
    pub tick: u64,
}

#[derive(Debug, Deserialize)]
pub struct PostChroniclePayload {
    #[serde(default = "default_author")]
    pub author_persona_id: String,
    #[serde(default = "default_world")]
    pub world_key: String,
    #[serde(default = "default_chron_cat")]
    pub category: String,
    pub title: String,
    pub summary: String,
}

fn default_author() -> String {
    "persona_elsword".to_string()
}
fn default_chron_cat() -> String {
    "town_lore".to_string()
}

#[derive(Debug, Deserialize)]
pub struct DrSnapshotPayload {
    #[serde(default = "default_dr_label")]
    pub label: String,
}

fn default_dr_label() -> String {
    "manual_checkpoint".to_string()
}

fn default_gate_passed() -> bool {
    true
}

pub(crate) async fn handle_list_silos(State(state): State<ApiState>) -> impl IntoResponse {
    let h = state.harness.lock().await;
    Json(json!({ "silos": h.list_character_silos() }))
}

pub(crate) async fn handle_inspect_silo(
    State(state): State<ApiState>,
    AxumPath(persona_id): AxumPath<String>,
) -> Response {
    let h = state.harness.lock().await;
    match h.inspect_character_silo(&persona_id) {
        Ok((summary, memories)) => {
            Json(json!({ "summary": summary, "memories": memories })).into_response()
        }
        Err(e) => map_err(e),
    }
}

pub(crate) async fn handle_write_silo_memory(
    State(state): State<ApiState>,
    AxumPath(persona_id): AxumPath<String>,
    Json(req): Json<WriteSiloMemoryPayload>,
) -> Response {
    let h = state.harness.lock().await;
    match h.write_character_memory(
        &persona_id,
        req.tier,
        req.lane,
        &req.key,
        &req.content,
        req.subject_persona.as_deref(),
        &req.world_key,
        req.tick,
        req.salience,
    ) {
        Ok(record) => Json(json!({ "saved": true, "memory": record })).into_response(),
        Err(e) => map_err(e),
    }
}

pub(crate) async fn handle_consolidate_silo(
    State(state): State<ApiState>,
    AxumPath(persona_id): AxumPath<String>,
    Json(req): Json<ConsolidateSiloPayload>,
) -> Response {
    let h = state.harness.lock().await;
    match h.consolidate_character_silo(&persona_id, req.current_tick) {
        Ok(report) => Json(report).into_response(),
        Err(e) => map_err(e),
    }
}

pub(crate) async fn handle_verify_silos(State(state): State<ApiState>) -> impl IntoResponse {
    let h = state.harness.lock().await;
    Json(h.verify_silo_isolation())
}

pub(crate) async fn handle_silo_pool_summary(
    State(state): State<ApiState>,
    AxumPath(persona_id): AxumPath<String>,
) -> Response {
    let h = state.harness.lock().await;
    match h.character_context_pool_summary(&persona_id) {
        Ok(summary) => Json(summary).into_response(),
        Err(e) => map_err(e),
    }
}

pub(crate) async fn handle_silo_pool_query(
    State(state): State<ApiState>,
    AxumPath(persona_id): AxumPath<String>,
    Json(req): Json<QueryContextPoolPayload>,
) -> Response {
    let h = state.harness.lock().await;
    match h.query_character_context_pool(&persona_id, &req.query, req.limit) {
        Ok(hits) => Json(json!({ "persona_id": persona_id, "hits": hits })).into_response(),
        Err(e) => map_err(e),
    }
}

pub(crate) async fn handle_silo_pool_sweep(
    State(state): State<ApiState>,
    AxumPath(persona_id): AxumPath<String>,
    Json(req): Json<SweepContextPoolPayload>,
) -> Response {
    let h = state.harness.lock().await;
    match h.sweep_character_context_pool(
        &persona_id,
        req.max_age_ms,
        req.max_batches,
        req.max_bytes,
    ) {
        Ok(report) => Json(report).into_response(),
        Err(e) => map_err(e),
    }
}

pub(crate) async fn handle_silo_quarantine(
    State(state): State<ApiState>,
    AxumPath(persona_id): AxumPath<String>,
    Json(req): Json<QuarantineSiloPayload>,
) -> Response {
    let h = state.harness.lock().await;
    match h.quarantine_character_silo(&persona_id, req.min_tier, &req.reason) {
        Ok(status) => Json(status).into_response(),
        Err(e) => map_err(e),
    }
}

pub(crate) async fn handle_silo_release(
    State(state): State<ApiState>,
    AxumPath(persona_id): AxumPath<String>,
    Json(req): Json<ReleaseSiloPayload>,
) -> Response {
    let h = state.harness.lock().await;
    match h.release_character_silo_quarantine(&persona_id, &req.cause_of_action) {
        Ok(status) => Json(status).into_response(),
        Err(e) => map_err(e),
    }
}

pub(crate) async fn handle_silo_dossier(
    State(state): State<ApiState>,
    AxumPath(persona_id): AxumPath<String>,
) -> Response {
    let h = state.harness.lock().await;
    match h.inspect_character_silo(&persona_id) {
        Ok((summary, memories)) => {
            let reflections: Vec<String> = memories
                .iter()
                .filter(|m| m.tier == CharacterMemoryTier::SemanticSummary)
                .map(|m| m.content.clone())
                .collect();
            let persona = h.resolve_persona(&persona_id, &summary.display_name);
            Json(json!({
                "persona_id": persona_id,
                "display_name": summary.display_name,
                "hero_id": persona.hero_id,
                "class_title": persona.class_title,
                "archetype": persona.archetype,
                "model_id": summary.model_id,
                "affective_state": summary.affective_state,
                "open_threads": summary.open_threads,
                "reflections": reflections,
                "bond_seeds": persona.bond_seeds,
                "behavioral_priors": persona.behavioral_priors,
                "isolation_tier": summary.isolation_tier,
                "soul_integrity_verified": summary.soul_integrity_verified,
                "chain_verified": summary.chain_verified,
                "context_pool": summary.context_pool,
            }))
            .into_response()
        }
        Err(e) => map_err(e),
    }
}

pub(crate) async fn handle_get_phases(State(state): State<ApiState>) -> impl IntoResponse {
    let h = state.harness.lock().await;
    Json(h.narrative_phase_plan())
}

pub(crate) async fn handle_advance_phase(
    State(state): State<ApiState>,
    Json(req): Json<AdvancePhasePayload>,
) -> impl IntoResponse {
    let mut h = state.harness.lock().await;
    let outcome = h.verify_and_roll_narrative_phase(req.gate_passed, &req.evidence, req.tick);
    Json(json!({
        "outcome": outcome,
        "plan": h.narrative_phase_plan(),
    }))
}

pub(crate) async fn handle_list_chronicle(State(state): State<ApiState>) -> impl IntoResponse {
    let h = state.harness.lock().await;
    Json(json!({
        "epoch": h.chronicle_epoch(),
        "entries": h.list_chronicle_entries(),
    }))
}

pub(crate) async fn handle_post_chronicle(
    State(state): State<ApiState>,
    Json(req): Json<PostChroniclePayload>,
) -> Response {
    let h = state.harness.lock().await;
    match h.post_chronicle_event(
        &req.author_persona_id,
        &req.world_key,
        &req.category,
        &req.title,
        &req.summary,
    ) {
        Ok(entry) => Json(json!({ "posted": true, "entry": entry })).into_response(),
        Err(e) => map_err(e),
    }
}

pub(crate) async fn handle_dr_snapshot(
    State(state): State<ApiState>,
    Json(req): Json<DrSnapshotPayload>,
) -> Response {
    let h = state.harness.lock().await;
    match h.create_silo_dr_backup(&req.label) {
        Ok(rec) => Json(rec).into_response(),
        Err(e) => map_err(e),
    }
}

pub(crate) async fn handle_dr_scrub(State(state): State<ApiState>) -> Response {
    let h = state.harness.lock().await;
    match h.scrub_silo_dr_backups() {
        Ok(rep) => Json(rep).into_response(),
        Err(e) => map_err(e),
    }
}

pub(crate) async fn handle_dr_recover(State(state): State<ApiState>) -> Response {
    let h = state.harness.lock().await;
    match h.recover_silo_dr_backup() {
        Ok((rec, restored_silos)) => {
            Json(json!({ "recovered": true, "backup": rec, "restored_silos": restored_silos }))
                .into_response()
        }
        Err(e) => map_err(e),
    }
}

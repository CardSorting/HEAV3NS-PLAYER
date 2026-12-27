// [LAYER: UI]
//! Axum HTTP/SSE Control Plane for Live `HEAV3NS-CLIENT` Roleplay Inhabitation & Emergence Observatory.

use crate::core::strategy_planner::RoleplayStrategyPlanner;
use crate::domain::action_types::SpatialUiRequest;
use crate::domain::harness_types::RoleplayPosture;
use crate::domain::native_types::{CuaBatchStep, RoleplayPencilDraft};
use crate::domain::observation_types::WorldObservation;
use crate::domain::persona_types::AgentPersona;
use crate::personas::blueprint::PersonaSpawnOptions;
use crate::personas::factory::CohortFactory;
use crate::plumbing::world_atlas::plan_world_route;
use crate::ui::http_cockpit::handle_cockpit_html;
use crate::ui::http_silo_routes::{
    handle_advance_phase, handle_consolidate_silo, handle_dr_recover, handle_dr_scrub,
    handle_dr_snapshot, handle_get_phases, handle_inspect_silo, handle_list_chronicle,
    handle_list_silos, handle_post_chronicle, handle_silo_dossier, handle_silo_pool_query,
    handle_silo_pool_summary, handle_silo_pool_sweep, handle_silo_quarantine, handle_silo_release,
    handle_verify_silos, handle_write_silo_memory,
};
pub use crate::ui::http_state::ApiState;
use crate::ui::http_state::map_err;
use crate::{build_living_world, spawn_cohort_preset, spawn_persona_cohort, verify_knc_social_wire};
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use std::sync::atomic::Ordering;

#[derive(Debug, Deserialize)]
pub struct TickRequest {
    pub observation: WorldObservation,
    #[serde(default = "default_dt")]
    pub dt: f32,
    #[serde(default)]
    pub force_roleplay_refresh: bool,
    #[serde(default)]
    pub async_strategy: bool,
}

fn default_dt() -> f32 {
    1.0 / 60.0
}

#[derive(Debug, Deserialize)]
pub struct RoleplayTurnPayload {
    pub observation: WorldObservation,
    #[serde(default)]
    pub persona: Option<AgentPersona>,
}

#[derive(Debug, Deserialize)]
pub struct LegionPayload {
    pub observation: WorldObservation,
}

#[derive(Debug, Deserialize)]
pub struct PreviewDraftPayload {
    pub persona_id: String,
    #[serde(default = "default_hero")]
    pub hero_id: String,
    #[serde(default = "default_world")]
    pub world_key: String,
    pub draft: RoleplayPencilDraft,
    #[serde(default)]
    pub recent_utterances: Vec<String>,
    #[serde(default = "default_dt")]
    pub dt: f32,
}

fn default_hero() -> String {
    "aisha".to_string()
}
fn default_world() -> String {
    "ruben_village".to_string()
}

#[derive(Debug, Deserialize)]
pub struct PostureRequest {
    pub posture: RoleplayPosture,
}

#[derive(Debug, Deserialize)]
pub struct OverrideRequest {
    pub active: bool,
}

#[derive(Debug, Deserialize)]
pub struct ZonePolicyRequest {
    pub policy: crate::plumbing::rp_room_policy::ZoneContainmentPolicy,
}

#[derive(Debug, Deserialize)]
pub struct SpatialUiPayload {
    pub observation: WorldObservation,
    pub request: SpatialUiRequest,
}

#[derive(Debug, Deserialize)]
pub struct SpatialUiBatchPayload {
    pub observation: WorldObservation,
    pub steps: Vec<CuaBatchStep>,
}

#[derive(Debug, Deserialize)]
pub struct RewindPayload {
    pub observation: WorldObservation,
    #[serde(default = "default_rewind_label")]
    pub label: String,
}

#[derive(Debug, Deserialize)]
pub struct RewindRestorePayload {
    pub snapshot_id: String,
}

#[derive(Debug, Deserialize)]
pub struct WorldRouteQuery {
    #[serde(default = "default_world")]
    pub from: String,
    #[serde(default = "default_to_world")]
    pub to: String,
}

fn default_to_world() -> String {
    "hamel_village".to_string()
}
fn default_rewind_label() -> String {
    "story_branch".to_string()
}

#[derive(Debug, Deserialize)]
pub struct PersonaSpawnSpec {
    pub hero: String,
    #[serde(default)]
    pub model_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SpawnFromFactoryPayload {
    pub factory_id: String,
    #[serde(default)]
    pub options: PersonaSpawnOptions,
}

#[derive(Debug, Deserialize)]
pub struct RunScenePayload {
    #[serde(default = "default_story")]
    pub story: String,
    #[serde(default)]
    pub cohort: Option<String>,
    #[serde(default)]
    pub contrast_models: Vec<String>,
    #[serde(default)]
    pub personas: Vec<PersonaSpawnSpec>,
    #[serde(default = "default_rounds")]
    pub rounds: u32,
    #[serde(default = "default_ticks_per_round")]
    pub ticks_per_round: u32,
    #[serde(default)]
    pub opening_human_chat: Option<String>,
}

fn default_story() -> String {
    "tpl_courtyard_tea".to_string()
}
fn default_rounds() -> u32 {
    6
}
fn default_ticks_per_round() -> u32 {
    6
}

pub fn route_catalog_entries() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        ("GET", "/", "Live interactive Roleplay & Emergence Observatory Cockpit UI"),
        ("GET", "/healthz", "Liveness probe"),
        ("GET", "/metrics", "Prometheus 0.0.4 metrics exposition"),
        ("GET", "/v1/player/routes", "Self-documenting HTTP route catalog"),
        ("GET", "/v1/player/state", "Live posture, override latch, directive & counters"),
        ("GET/POST", "/v1/player/zone-policy", "Inspect or switch ZoneContainmentPolicy (rp_room_slot_only vs peaceful_town_observatory)"),
        ("GET/POST", "/v1/player/personas", "List active personas or register custom AgentPersona"),
        ("GET", "/v1/player/personas/factories", "List hero factories & cohort presets"),
        ("POST", "/v1/player/personas/spawn", "Spawn persona from factory with overrides"),
        ("GET", "/v1/player/silos", "List all character cognitive silo summaries"),
        ("POST", "/v1/player/silos/verify", "Cryptographic SHA-256 chain, GLXB v2, Soul Vault & zero-leak audit"),
        ("POST", "/v1/player/silos/dr/{snapshot,scrub,recover}", "Arbiter SHA-256 Disaster Recovery over silos"),
        ("GET", "/v1/player/silos/:persona_id", "Inspect private LUMI-MEMORY/1 silo records"),
        ("GET", "/v1/player/silos/:persona_id/dossier", "Character Psychological & Behavioral Dossier (PAD, threads, reflections)"),
        ("POST", "/v1/player/silos/:persona_id/{memory,consolidate}", "Guarded memory write or Stanford reflection consolidation"),
        ("GET/POST", "/v1/player/silos/:persona_id/pool{,/query,/sweep}", "8-shard GLXB v2 compressed context pool inspection, recall & sweep"),
        ("POST", "/v1/player/silos/:persona_id/{quarantine,release}", "5-tier Padded Room containment escalation & audited release"),
        ("GET/POST", "/v1/player/chronicle", "Strictly-public WorldChronicleBlackboard read/post"),
        ("GET/POST", "/v1/player/phases{,/advance}", "Auto-Rolling Narrative Phases & Milestones"),
        ("GET/POST", "/v1/player/{flow-status,modal-warmup}", "Modal HEAV3NS-FLOW health & RTX PRO 6000 wakeup"),
        ("GET", "/v1/player/world-route", "15-world Elrios atlas route planner"),
        ("POST", "/v1/player/{tick,roleplay/turn,scene}", "60 Hz reflex tick, single RP turn & multi-persona scene runner"),
        ("POST", "/v1/player/{legion,preview-draft}", "4-Scout Social Legion & Pencil-First draft preview"),
        ("POST", "/v1/player/{posture,override}", "5-stop RoleplayPosture dial & 0ms Human Override latch"),
        ("POST", "/v1/player/spatial-ui{,/batch}", "Outcome-verified Spatial UI single & batch settlement"),
        ("POST", "/v1/player/rewind{,/restore}", "Atomic RWND world+silo SHA-256 time-machine rewind"),
        ("POST", "/v1/player/knc/verify", "Native elsword-client-core KNC social wire check"),
    ]
}

pub fn build_router(state: ApiState) -> Router {
    Router::new()
        .route("/", get(handle_cockpit_html))
        .route("/healthz", get(handle_healthz))
        .route("/metrics", get(handle_metrics))
        .route("/v1/player/routes", get(handle_routes))
        .route("/v1/player/state", get(handle_state))
        .route(
            "/v1/player/zone-policy",
            get(handle_get_zone_policy).post(handle_set_zone_policy),
        )
        .route("/v1/player/personas", get(handle_list_personas).post(handle_register_persona))
        .route("/v1/player/personas/factories", get(handle_list_persona_factories))
        .route("/v1/player/personas/spawn", post(handle_spawn_persona_from_factory))
        .route("/v1/player/silos", get(handle_list_silos))
        .route("/v1/player/silos/verify", post(handle_verify_silos))
        .route("/v1/player/silos/dr/snapshot", post(handle_dr_snapshot))
        .route("/v1/player/silos/dr/scrub", post(handle_dr_scrub))
        .route("/v1/player/silos/dr/recover", post(handle_dr_recover))
        .route("/v1/player/silos/:persona_id", get(handle_inspect_silo))
        .route("/v1/player/silos/:persona_id/dossier", get(handle_silo_dossier))
        .route("/v1/player/silos/:persona_id/memory", post(handle_write_silo_memory))
        .route("/v1/player/silos/:persona_id/consolidate", post(handle_consolidate_silo))
        .route("/v1/player/silos/:persona_id/pool", get(handle_silo_pool_summary))
        .route("/v1/player/silos/:persona_id/pool/query", post(handle_silo_pool_query))
        .route("/v1/player/silos/:persona_id/pool/sweep", post(handle_silo_pool_sweep))
        .route("/v1/player/silos/:persona_id/quarantine", post(handle_silo_quarantine))
        .route("/v1/player/silos/:persona_id/release", post(handle_silo_release))
        .route("/v1/player/chronicle", get(handle_list_chronicle).post(handle_post_chronicle))
        .route("/v1/player/phases", get(handle_get_phases))
        .route("/v1/player/phases/advance", post(handle_advance_phase))
        .route("/v1/player/flow-status", get(handle_flow_status))
        .route("/v1/player/world-route", get(handle_world_route))
        .route("/v1/player/modal-warmup", post(handle_modal_warmup))
        .route("/v1/player/tick", post(handle_tick))
        .route("/v1/player/roleplay/turn", post(handle_roleplay_turn))
        .route("/v1/player/scene", post(handle_run_scene))
        .route("/v1/player/legion", post(handle_legion))
        .route("/v1/player/preview-draft", post(handle_preview_draft))
        .route("/v1/player/posture", post(handle_posture))
        .route("/v1/player/override", post(handle_override))
        .route("/v1/player/spatial-ui", post(handle_spatial_ui))
        .route("/v1/player/spatial-ui/batch", post(handle_spatial_ui_batch))
        .route("/v1/player/rewind", post(handle_rewind))
        .route("/v1/player/rewind/restore", post(handle_rewind_restore))
        .route("/v1/player/knc/verify", post(handle_knc_verify))
        .with_state(state)
}

async fn handle_healthz() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "service": "heav3ns-player",
        "mode": "roleplay_emergence_observatory",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

async fn handle_routes() -> impl IntoResponse {
    let routes: Vec<_> = route_catalog_entries()
        .into_iter()
        .map(|(method, path, desc)| json!({ "method": method, "path": path, "description": desc }))
        .collect();
    Json(json!({
        "service": "heav3ns-player",
        "version": env!("CARGO_PKG_VERSION"),
        "count": routes.len(),
        "routes": routes,
    }))
}

async fn handle_get_zone_policy(State(state): State<ApiState>) -> impl IntoResponse {
    let h = state.harness.lock().await;
    Json(json!({
        "zone_policy": h.zone_policy(),
        "is_rp_room_only": h.zone_policy().is_rp_room_only(),
    }))
}

async fn handle_set_zone_policy(
    State(state): State<ApiState>,
    Json(req): Json<ZonePolicyRequest>,
) -> impl IntoResponse {
    let mut h = state.harness.lock().await;
    h.set_zone_policy(req.policy);
    Json(json!({
        "zone_policy": h.zone_policy(),
        "is_rp_room_only": h.zone_policy().is_rp_room_only(),
    }))
}

async fn handle_metrics(State(state): State<ApiState>) -> impl IntoResponse {
    let flow_status = state.flow.gateway_status().await;
    let h = state.harness.lock().await;
    let c = h.counters();
    let avg_us = if c.latencies_us.is_empty() {
        0.0
    } else {
        (c.latencies_us.iter().copied().sum::<u64>() as f64) / (c.latencies_us.len() as f64)
    };
    let text = format!(
        "# HELP heav3ns_player_ticks_total Total 60Hz social locomotion ticks processed\n\
         # TYPE heav3ns_player_ticks_total counter\n\
         heav3ns_player_ticks_total {}\n\
         # HELP heav3ns_player_public_messages_total Total in-character public messages emitted\n\
         # TYPE heav3ns_player_public_messages_total counter\n\
         heav3ns_player_public_messages_total {}\n\
         # HELP heav3ns_player_whispers_total Total private persona whispers emitted\n\
         # TYPE heav3ns_player_whispers_total counter\n\
         heav3ns_player_whispers_total {}\n\
         # HELP heav3ns_player_emotes_total Total roleplay emotes performed\n\
         # TYPE heav3ns_player_emotes_total counter\n\
         heav3ns_player_emotes_total {}\n\
         # HELP heav3ns_player_human_yields_total Total instant 0ms human override yields\n\
         # TYPE heav3ns_player_human_yields_total counter\n\
         heav3ns_player_human_yields_total {}\n\
         # HELP heav3ns_player_reflex_avg_us Average social reflex loop latency in microseconds\n\
         # TYPE heav3ns_player_reflex_avg_us gauge\n\
         heav3ns_player_reflex_avg_us {:.2}\n\
         # HELP heav3ns_player_flow_live_calls_total Total live Modal/HEAV3NS-FLOW gateway calls\n\
         # TYPE heav3ns_player_flow_live_calls_total counter\n\
         heav3ns_player_flow_live_calls_total {}\n\
         # HELP heav3ns_player_flow_cached_tokens_total Total prompt tokens served from HEAV3NS-FLOW KV cache\n\
         # TYPE heav3ns_player_flow_cached_tokens_total counter\n\
         heav3ns_player_flow_cached_tokens_total {}\n",
        c.ticks_processed,
        c.public_messages_emitted,
        c.whispers_emitted,
        c.emotes_emitted,
        c.human_yields,
        avg_us,
        flow_status.live_calls,
        flow_status.total_cached_tokens,
    );
    (
        StatusCode::OK,
        [("content-type", "text/plain; version=0.0.4; charset=utf-8")],
        text,
    )
}

async fn handle_list_personas(State(state): State<ApiState>) -> impl IntoResponse {
    let h = state.harness.lock().await;
    Json(json!({ "personas": h.list_personas() }))
}

async fn handle_register_persona(
    State(state): State<ApiState>,
    Json(persona): Json<AgentPersona>,
) -> impl IntoResponse {
    let mut h = state.harness.lock().await;
    let id = persona.persona_id.clone();
    h.register_persona(persona);
    Json(json!({ "ok": true, "persona_id": id }))
}

async fn handle_list_persona_factories(State(state): State<ApiState>) -> impl IntoResponse {
    let h = state.harness.lock().await;
    Json(json!({
        "factories": h.list_persona_factories(),
        "cohort_presets": CohortFactory::list_presets(),
    }))
}

async fn handle_spawn_persona_from_factory(
    State(state): State<ApiState>,
    Json(req): Json<SpawnFromFactoryPayload>,
) -> Response {
    let mut h = state.harness.lock().await;
    match h.spawn_from_factory(&req.factory_id, &req.options) {
        Ok(persona) => Json(json!({ "ok": true, "persona": persona })).into_response(),
        Err(e) => map_err(e),
    }
}

async fn handle_flow_status(State(state): State<ApiState>) -> impl IntoResponse {
    Json(state.flow.gateway_status().await)
}

async fn handle_world_route(Query(q): Query<WorldRouteQuery>) -> impl IntoResponse {
    Json(plan_world_route(&q.from, &q.to))
}

async fn handle_modal_warmup(State(state): State<ApiState>) -> Response {
    match state.flow.warmup_gateway().await {
        Ok(status) => Json(status).into_response(),
        Err(e) => map_err(e),
    }
}

async fn handle_state(State(state): State<ApiState>) -> impl IntoResponse {
    let flow_status = state.flow.gateway_status().await;
    let h = state.harness.lock().await;
    let c = h.counters();
    Json(json!({
        "posture": h.posture(),
        "human_override_latched": h.is_human_override_latched(),
        "latest_directive": h.current_directive(),
        "registered_personas": h.list_personas().len(),
        "hysteresis_folds": h.hysteresis_fold_count(),
        "flow_gateway": flow_status,
        "roleplay_refresh_in_flight": state.refresh_in_flight.load(Ordering::Relaxed),
        "counters": {
            "ticks_processed": c.ticks_processed,
            "public_messages_emitted": c.public_messages_emitted,
            "whispers_emitted": c.whispers_emitted,
            "emotes_emitted": c.emotes_emitted,
            "dice_rolls_emitted": c.dice_rolls_emitted,
            "human_yields": c.human_yields,
            "spatial_ui_ops": c.spatial_ui_ops,
            "rewind_checkpoints": c.rewind_checkpoints,
            "rewind_restores": c.rewind_restores,
            "pencil_previews": c.pencil_previews,
            "legion_consults": c.legion_consults,
        },
        "rewind_checkpoints": h.list_rewind_checkpoints(),
    }))
}

async fn handle_tick(State(state): State<ApiState>, Json(req): Json<TickRequest>) -> Response {
    if req.async_strategy {
        let (frame, maybe_bg) = {
            let mut h = state.harness.lock().await;
            let frame = match h.process_observation_reflex_only(&req.observation, req.dt) {
                Ok(f) => f,
                Err(e) => return map_err(e),
            };
            let should_bg = h.should_refresh_roleplay(&req.observation, req.force_roleplay_refresh)
                && !state.refresh_in_flight.swap(true, Ordering::AcqRel);
            let bg = if should_bg {
                let persona =
                    h.resolve_persona(&req.observation.persona_id, &req.observation.hero_id);
                Some((
                    persona,
                    req.observation.clone(),
                    h.recent_summary_for(&req.observation),
                    h.active_phase_anchor(),
                ))
            } else {
                None
            };
            (frame, bg)
        };

        if let Some((persona, bg_obs, summary, phase_anchor)) = maybe_bg {
            let bg_state = state.clone();
            tokio::spawn(async move {
                if let Ok((directive, _est_tokens)) = RoleplayStrategyPlanner::compute_roleplay_turn(
                    bg_state.flow.as_ref(),
                    bg_state.micro.as_ref(),
                    bg_state.silos.as_ref(),
                    bg_state.chronicle.as_ref(),
                    &persona,
                    &bg_obs,
                    &summary,
                    &phase_anchor,
                )
                .await
                {
                    let mut h = bg_state.harness.lock().await;
                    let _ = h.apply_external_directive(&persona, &bg_obs, directive);
                }
                bg_state.refresh_in_flight.store(false, Ordering::Release);
            });
        }
        return Json(frame).into_response();
    }

    let mut h = state.harness.lock().await;
    match h
        .process_observation(&req.observation, req.dt, req.force_roleplay_refresh)
        .await
    {
        Ok(frame) => Json(frame).into_response(),
        Err(e) => map_err(e),
    }
}

async fn handle_roleplay_turn(
    State(state): State<ApiState>,
    Json(req): Json<RoleplayTurnPayload>,
) -> Response {
    let (persona, summary, phase_anchor) = {
        let h = state.harness.lock().await;
        let p = req
            .persona
            .unwrap_or_else(|| h.resolve_persona(&req.observation.persona_id, &req.observation.hero_id));
        (p, h.recent_summary_for(&req.observation), h.active_phase_anchor())
    };
    match RoleplayStrategyPlanner::compute_roleplay_turn(
        state.flow.as_ref(),
        state.micro.as_ref(),
        state.silos.as_ref(),
        state.chronicle.as_ref(),
        &persona,
        &req.observation,
        &summary,
        &phase_anchor,
    )
    .await
    {
        Ok((directive, _est_tokens)) => {
            let mut h = state.harness.lock().await;
            if let Err(e) =
                h.apply_external_directive(&persona, &req.observation, directive.clone())
            {
                return map_err(e);
            }
            Json(directive).into_response()
        }
        Err(e) => map_err(e),
    }
}

async fn handle_run_scene(
    State(state): State<ApiState>,
    Json(req): Json<RunScenePayload>,
) -> Response {
    let flow_status = state.flow.gateway_status().await;
    let mut world = match build_living_world("http-scene", &req.story) {
        Ok(w) => w,
        Err(e) => return map_err(e),
    };
    if let Some(ref preset) = req.cohort {
        if let Err(e) =
            spawn_cohort_preset(&mut world, preset, &flow_status.model, &req.contrast_models)
        {
            return map_err(e);
        }
    } else {
        let specs: Vec<(String, Option<String>)> = if req.personas.is_empty() {
            vec![
                ("aisha".to_string(), None),
                ("raven".to_string(), None),
                ("eve".to_string(), None),
            ]
        } else {
            req.personas
                .into_iter()
                .map(|p| (p.hero, p.model_id))
                .collect()
        };
        if let Err(e) = spawn_persona_cohort(&mut world, &specs, &flow_status.model) {
            return map_err(e);
        }
    }
    if let Some(ref opening) = req.opening_human_chat {
        world.inject_human_chat("Traveler", opening);
    }

    let mut h = state.harness.lock().await;
    match h
        .run_social_scene(
            &mut world,
            req.rounds.clamp(1, 30),
            req.ticks_per_round.clamp(1, 20),
            1.0 / 60.0,
        )
        .await
    {
        Ok(summary) => Json(summary).into_response(),
        Err(e) => map_err(e),
    }
}

async fn handle_legion(State(state): State<ApiState>, Json(req): Json<LegionPayload>) -> Response {
    let mut h = state.harness.lock().await;
    match h.consult_social_legion(&req.observation) {
        Ok(brief) => Json(brief).into_response(),
        Err(e) => map_err(e),
    }
}

async fn handle_preview_draft(
    State(state): State<ApiState>,
    Json(req): Json<PreviewDraftPayload>,
) -> Response {
    let mut h = state.harness.lock().await;
    let persona = h.resolve_persona(&req.persona_id, &req.hero_id);
    match h.preview_roleplay_draft(
        &persona,
        &req.world_key,
        &req.draft,
        &req.recent_utterances,
        req.dt,
    ) {
        Ok(report) => Json(report).into_response(),
        Err(e) => map_err(e),
    }
}

async fn handle_posture(
    State(state): State<ApiState>,
    Json(req): Json<PostureRequest>,
) -> impl IntoResponse {
    let mut h = state.harness.lock().await;
    h.set_posture(req.posture);
    Json(json!({ "ok": true, "posture": h.posture() }))
}

async fn handle_override(
    State(state): State<ApiState>,
    Json(req): Json<OverrideRequest>,
) -> impl IntoResponse {
    let mut h = state.harness.lock().await;
    h.set_human_override(req.active);
    Json(json!({
        "ok": true,
        "human_override_latched": h.is_human_override_latched()
    }))
}

async fn handle_spatial_ui(
    State(state): State<ApiState>,
    Json(req): Json<SpatialUiPayload>,
) -> Response {
    let mut h = state.harness.lock().await;
    match h
        .execute_spatial_ui_action(&req.observation, &req.request)
        .await
    {
        Ok(receipt) => Json(receipt).into_response(),
        Err(e) => map_err(e),
    }
}

async fn handle_spatial_ui_batch(
    State(state): State<ApiState>,
    Json(req): Json<SpatialUiBatchPayload>,
) -> Response {
    let mut h = state.harness.lock().await;
    match h.execute_spatial_ui_batch(&req.observation, &req.steps).await {
        Ok(report) => Json(report).into_response(),
        Err(e) => map_err(e),
    }
}

async fn handle_rewind(State(state): State<ApiState>, Json(req): Json<RewindPayload>) -> Response {
    let blob = serde_json::to_vec(&req.observation).unwrap_or_default();
    let mut h = state.harness.lock().await;
    match h.save_rewind_checkpoint(&req.observation, &req.label, blob) {
        Ok(snap) => Json(snap).into_response(),
        Err(e) => map_err(e),
    }
}

async fn handle_rewind_restore(
    State(state): State<ApiState>,
    Json(req): Json<RewindRestorePayload>,
) -> Response {
    let mut h = state.harness.lock().await;
    match h.restore_rewind_checkpoint(&req.snapshot_id, None) {
        Ok(res) => Json(res).into_response(),
        Err(e) => map_err(e),
    }
}

async fn handle_knc_verify() -> Response {
    match verify_knc_social_wire() {
        Ok(rep) => Json(rep).into_response(),
        Err(e) => map_err(e),
    }
}

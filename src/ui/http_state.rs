// [LAYER: UI]
//! Shared Axum Control-Plane State & HTTP Error Mapper (`ApiState`, `map_err`; acyclic leaf).

use crate::core::harness_orchestrator::PlayerHarness;
use crate::domain::errors::PlayerError;
use crate::domain::interfaces::{
    IFlowRoleplayGateway, IMicroSpatialSubstrate, IPersonaSiloPool, IWorldChronicleBlackboard,
};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct ApiState {
    pub harness: Arc<Mutex<PlayerHarness>>,
    pub flow: Arc<dyn IFlowRoleplayGateway>,
    pub micro: Arc<dyn IMicroSpatialSubstrate>,
    pub silos: Arc<dyn IPersonaSiloPool>,
    pub chronicle: Arc<dyn IWorldChronicleBlackboard>,
    pub refresh_in_flight: Arc<AtomicBool>,
}

pub(crate) fn map_err(err: PlayerError) -> Response {
    let status = match &err {
        PlayerError::PostureDenied(_) | PlayerError::HumanOverrideActive(_) => {
            StatusCode::FORBIDDEN
        }
        PlayerError::PersonaNotFound(_) => StatusCode::NOT_FOUND,
        PlayerError::Validation(_)
        | PlayerError::RepetitionBlocked(_)
        | PlayerError::SpatialMediationFailed(_) => StatusCode::BAD_REQUEST,
        PlayerError::FlowGateway(_) => StatusCode::BAD_GATEWAY,
        PlayerError::WalCorruption(_)
        | PlayerError::StorageIo(_)
        | PlayerError::Environment(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (status, Json(json!({ "error": err.to_string() }))).into_response()
}

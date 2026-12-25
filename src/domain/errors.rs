// [LAYER: DOMAIN]
//! Typed fail-closed errors for `heav3ns-player` Roleplay & Emergence Harness (0% I/O).

use thiserror::Error;

#[derive(Debug, Error)]
pub enum PlayerError {
    #[error("POSTURE_DENIED: {0}")]
    PostureDenied(String),

    #[error("HUMAN_OVERRIDE_ACTIVE: {0}")]
    HumanOverrideActive(String),

    #[error("PERSONA_NOT_FOUND: {0}")]
    PersonaNotFound(String),

    #[error("REPETITION_BLOCKED: {0}")]
    RepetitionBlocked(String),

    #[error("SPATIAL_MEDIATION_FAILED: {0}")]
    SpatialMediationFailed(String),

    #[error("FLOW_GATEWAY_ERROR: {0}")]
    FlowGateway(String),

    #[error("WAL_CORRUPTION: {0}")]
    WalCorruption(String),

    #[error("STORAGE_IO_ERROR: {0}")]
    StorageIo(String),

    #[error("ENVIRONMENT_ERROR: {0}")]
    Environment(String),

    #[error("VALIDATION_ERROR: {0}")]
    Validation(String),
}

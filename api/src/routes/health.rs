use crate::aptly::AptlyClient;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use serde::Serialize;
use std::sync::Arc;

#[derive(Serialize)]
pub struct HealthResponse {
    pub aptly: AptlyStatus,
}

#[derive(Serialize)]
pub enum AptlyStatus {
    Ok,
    Unreachable,
}

pub async fn health(
    State(aptly): State<Arc<AptlyClient>>,
) -> Result<Json<HealthResponse>, StatusCode> {
    match aptly.healthy().await {
        Ok(()) => Ok(Json(HealthResponse {
            aptly: AptlyStatus::Ok,
        })),
        Err(e) => {
            tracing::warn!(error = %e, "aptly health check failed");
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

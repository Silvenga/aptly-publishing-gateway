use crate::aptly::AptlyClient;
use axum::extract::State;
use axum::http::StatusCode;
use std::sync::Arc;

pub async fn publish(State(_aptly): State<Arc<AptlyClient>>) -> StatusCode {
    StatusCode::NOT_IMPLEMENTED
}

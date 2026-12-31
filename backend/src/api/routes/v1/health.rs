use crate::state::AppState;
use axum::{Json, Router, routing::get};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: String,
}

#[utoipa::path(get, path = "/health", responses((status = 200, description = "Process is responding", body = HealthResponse)))]
pub async fn health(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: state.config.service_name.clone(),
    })
}

#[utoipa::path(get, path = "/ready", responses((status = 200, description = "Configured dependencies are ready"), (status = 503, description = "A configured dependency is unavailable")))]
pub async fn ready(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    let checks = state.readiness().await;
    let ready = checks.values().all(|ok| *ok);
    let status = if ready {
        axum::http::StatusCode::OK
    } else {
        axum::http::StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        Json(
            serde_json::json!({"status": if ready {"ready"} else {"not_ready"}, "checks": checks}),
        ),
    )
        .into_response()
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
}

use crate::{router, state::AppState};
use axum::{Json, Router, routing::get};
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;

async fn openapi() -> Json<utoipa::openapi::OpenApi> {
    Json(crate::router::ApiDoc::openapi())
}

pub async fn build_app(state: AppState) -> Router {
    router::router(state)
        .route("/api-docs/openapi.json", get(openapi))
        .layer(TraceLayer::new_for_http())
}

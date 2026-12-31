use crate::{router, state::AppState};
use axum::{
    Json, Router,
    http::{HeaderName, HeaderValue, Method, header},
    routing::get,
};
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    trace::TraceLayer,
};
use utoipa::OpenApi;

const DEFAULT_CORS_ORIGINS: &[&str] = &[
    "https://admesh-network.vercel.app",
    "https://admesh-test-site.vercel.app",
    "http://localhost:5173",
    "http://127.0.0.1:5173",
];

fn build_cors_layer() -> CorsLayer {
    let raw_origins = std::env::var("CORS_ALLOWED_ORIGINS").unwrap_or_default();
    let parsed_origins: Vec<HeaderValue> = if raw_origins.trim().is_empty() {
        DEFAULT_CORS_ORIGINS
            .iter()
            .filter_map(|origin| HeaderValue::from_str(origin).ok())
            .collect()
    } else {
        raw_origins
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .filter_map(|origin| HeaderValue::from_str(origin).ok())
            .collect()
    };

    CorsLayer::new()
        .allow_origin(AllowOrigin::list(parsed_origins))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::ACCEPT,
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("x-dev-org-id"),
            HeaderName::from_static("x-dev-publisher-name"),
            HeaderName::from_static("x-dev-user-id"),
            HeaderName::from_static("x-file-name"),
            HeaderName::from_static("x-request-id"),
        ])
}

async fn openapi() -> Json<utoipa::openapi::OpenApi> {
    Json(crate::router::ApiDoc::openapi())
}

pub async fn build_app(state: AppState) -> Router {
    router::router(state)
        .route("/api-docs/openapi.json", get(openapi))
        .layer(build_cors_layer())
        .layer(TraceLayer::new_for_http())
}

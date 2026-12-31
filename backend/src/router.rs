use crate::{api::routes::v1, state::AppState};
use axum::Router;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        v1::health::health,
        v1::health::ready,
        v1::publishers::get_me,
        v1::publishers::list_websites,
        v1::publishers::get_website_config,
        v1::publishers::refresh_website_config,
        v1::publishers::scan_website,
        v1::publishers::list_website_scans,
        v1::publishers::get_integration_bundle,
        v1::publishers::get_integration_diagnostics,
        v1::publishers::get_public_website_config,
        v1::publishers::get_public_sdk_js,
    ),
    components(schemas(v1::health::HealthResponse)),
    tags(
        (name = "system", description = "Health and readiness"),
        (name = "publishers", description = "Publisher profile, websites, verification, placements, and config"),
        (name = "public-integrations", description = "Public read-only website integration configuration"),
    )
)]
pub struct ApiDoc;

pub fn router(state: AppState) -> Router {
    Router::new()
        .nest(crate::constants::API_PREFIX, v1::router())
        .merge(v1::health::router())
        .with_state(state)
}

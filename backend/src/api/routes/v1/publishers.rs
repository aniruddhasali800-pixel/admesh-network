use crate::{
    api::{
        dto::{
            requests::{
                CreatePlacementRequest, CreateWebsiteRequest, StartVerificationRequest,
                UpdatePlacementRequest, UpdatePublisherProfileRequest, UpdateWebsiteRequest,
            },
            responses::DeleteResponse,
        },
        extractors::AuthenticatedPublisher,
        response,
    },
    modules::{
        placements::{AdFormat, CreatePlacementInput, PlacementType, UpdatePlacementInput},
        publishers::{PublisherError, UpdatePublisherProfileInput},
        websites::{CreateWebsiteInput, UpdateWebsiteInput},
    },
    state::AppState,
};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
    routing::{get, patch, post},
};
use uuid::Uuid;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/me", get(get_me))
        .route("/profile", get(get_profile).patch(update_profile))
        .route("/websites", get(list_websites).post(create_website))
        .route(
            "/websites/{id}",
            get(get_website)
                .patch(update_website)
                .delete(delete_website),
        )
        .route("/websites/{id}/verify", post(start_verification))
        .route("/websites/{id}/verification", get(get_verification_status))
        .route(
            "/websites/{id}/verification/check",
            post(check_verification),
        )
        .route("/websites/{id}/config", get(get_website_config))
        .route(
            "/websites/{id}/config/refresh",
            post(refresh_website_config),
        )
        .route("/websites/{id}/scan", post(scan_website))
        .route("/websites/{id}/scans", get(list_website_scans))
        .route("/websites/{id}/integration", get(get_integration_bundle))
        .route(
            "/websites/{id}/integration/diagnostics",
            get(get_integration_diagnostics),
        )
        .route(
            "/websites/{id}/placements",
            get(list_placements).post(create_placement),
        )
        .route(
            "/placements/{id}",
            patch(update_placement).delete(delete_placement),
        )
}

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/{public_site_id}/config", get(get_public_website_config))
        .route("/{public_site_id}/sdk.js", get(get_public_sdk_js))
}

fn infer_base_url(headers: &HeaderMap) -> String {
    if let Ok(env_base) = std::env::var("PUBLIC_API_BASE_URL") {
        let trimmed = env_base.trim();
        if !trimmed.is_empty() {
            return trimmed.trim_end_matches('/').to_string();
        }
    }
    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .filter(|s| *s == "http" || *s == "https")
        .unwrap_or("http");
    let host = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .filter(|s| !s.is_empty())
        .unwrap_or("localhost:8080");
    format!("{proto}://{host}")
}

#[utoipa::path(
    get,
    path = "/api/v1/publishers/me",
    tag = "publishers",
    responses((status = 200, description = "Current publisher profile"))
)]
async fn get_me(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
) -> Result<impl IntoResponse, PublisherError> {
    let profile = state.publisher_service.get_me(&principal).await?;
    Ok(response::json(StatusCode::OK, profile))
}

async fn get_profile(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
) -> Result<impl IntoResponse, PublisherError> {
    let profile = state.publisher_service.get_me(&principal).await?;
    Ok(response::json(StatusCode::OK, profile))
}

async fn update_profile(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Json(body): Json<UpdatePublisherProfileRequest>,
) -> Result<impl IntoResponse, PublisherError> {
    let updated = state
        .publisher_service
        .update_profile(
            &principal,
            UpdatePublisherProfileInput {
                display_name: body.display_name,
                contact_email: body.contact_email,
                country: body.country,
                status: body.status,
                settings: body.settings,
            },
        )
        .await?;
    Ok(response::json(StatusCode::OK, updated))
}

#[utoipa::path(
    get,
    path = "/api/v1/publishers/websites",
    tag = "publishers",
    responses((status = 200, description = "List publisher websites"))
)]
async fn list_websites(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
) -> Result<impl IntoResponse, PublisherError> {
    let websites = state.publisher_service.list_websites(&principal).await?;
    Ok(response::json(StatusCode::OK, websites))
}

async fn create_website(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Json(body): Json<CreateWebsiteRequest>,
) -> Result<impl IntoResponse, PublisherError> {
    let created = state
        .publisher_service
        .register_website(
            &principal,
            CreateWebsiteInput {
                name: body.name,
                domain: body.domain,
                category: body.category,
                description: body.description,
                country: body.country,
                language: body.language,
            },
        )
        .await?;
    Ok(response::json(StatusCode::CREATED, created))
}

async fn get_website(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, PublisherError> {
    let site = state.publisher_service.get_website(&principal, id).await?;
    Ok(response::json(StatusCode::OK, site))
}

async fn update_website(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateWebsiteRequest>,
) -> Result<impl IntoResponse, PublisherError> {
    let updated = state
        .publisher_service
        .update_website(
            &principal,
            id,
            UpdateWebsiteInput {
                name: body.name,
                domain: body.domain,
                category: body.category,
                description: body.description,
                country: body.country,
                language: body.language,
                status: body.status,
            },
        )
        .await?;
    Ok(response::json(StatusCode::OK, updated))
}

async fn delete_website(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, PublisherError> {
    state
        .publisher_service
        .delete_website(&principal, id)
        .await?;
    Ok(response::json(
        StatusCode::OK,
        DeleteResponse { deleted: true, id },
    ))
}

async fn start_verification(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
    Json(body): Json<StartVerificationRequest>,
) -> Result<impl IntoResponse, PublisherError> {
    let outcome = state
        .publisher_service
        .start_domain_verification(&principal, id, body.method)
        .await?;
    Ok(response::json(StatusCode::OK, outcome))
}

async fn get_verification_status(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, PublisherError> {
    let snapshot = state
        .publisher_service
        .get_domain_verification(&principal, id)
        .await?;
    Ok(response::json(StatusCode::OK, snapshot))
}

async fn check_verification(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, PublisherError> {
    let result = state
        .publisher_service
        .check_domain_verification(&principal, id)
        .await?;
    Ok(response::json(StatusCode::OK, result))
}

#[utoipa::path(
    get,
    path = "/api/v1/publishers/websites/{id}/config",
    tag = "publishers",
    params(("id" = String, Path, description = "Website UUID")),
    responses((status = 200, description = "Dynamic website JSON configuration"))
)]
async fn get_website_config(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, PublisherError> {
    let config = state
        .publisher_service
        .get_website_config(&principal, id)
        .await?;
    Ok(response::json(StatusCode::OK, config))
}

#[utoipa::path(
    post,
    path = "/api/v1/publishers/websites/{id}/config/refresh",
    tag = "publishers",
    params(("id" = String, Path, description = "Website UUID")),
    responses((status = 200, description = "Refreshed website JSON configuration"))
)]
async fn refresh_website_config(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, PublisherError> {
    let config = state
        .publisher_service
        .refresh_website_config(&principal, id)
        .await?;
    Ok(response::json(StatusCode::OK, config))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/integrations/{public_site_id}/config",
    tag = "public-integrations",
    params(("public_site_id" = String, Path, description = "Public website identifier (e.g. site_...)")),
    responses(
        (status = 200, description = "Public read-only website configuration"),
        (status = 404, description = "Configuration not found")
    )
)]
async fn get_public_website_config(
    State(state): State<AppState>,
    Path(public_site_id): Path<String>,
) -> Result<impl IntoResponse, PublisherError> {
    let config = state
        .publisher_service
        .get_public_website_config(&public_site_id)
        .await?;
    Ok(response::json(StatusCode::OK, config))
}

#[utoipa::path(
    post,
    path = "/api/v1/publishers/websites/{id}/scan",
    tag = "publishers",
    params(("id" = String, Path, description = "Website UUID")),
    responses((status = 200, description = "Run an SSRF-protected static HTML scan for the website"))
)]
async fn scan_website(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, PublisherError> {
    let scan = state.publisher_service.scan_website(&principal, id).await?;
    Ok(response::json(StatusCode::OK, scan))
}

#[utoipa::path(
    get,
    path = "/api/v1/publishers/websites/{id}/scans",
    tag = "publishers",
    params(("id" = String, Path, description = "Website UUID")),
    responses((status = 200, description = "List scan history for the website"))
)]
async fn list_website_scans(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, PublisherError> {
    let scans = state
        .publisher_service
        .list_website_scans(&principal, id)
        .await?;
    Ok(response::json(StatusCode::OK, scans))
}

#[utoipa::path(
    get,
    path = "/api/v1/publishers/websites/{id}/integration",
    tag = "publishers",
    params(("id" = String, Path, description = "Website UUID")),
    responses((status = 200, description = "Website integration snippets and URLs"))
)]
async fn get_integration_bundle(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, PublisherError> {
    let base_url = infer_base_url(&headers);
    let bundle = state
        .publisher_service
        .get_integration_bundle(&principal, id, &base_url)
        .await?;
    Ok(response::json(StatusCode::OK, bundle))
}

#[utoipa::path(
    get,
    path = "/api/v1/publishers/websites/{id}/integration/diagnostics",
    tag = "publishers",
    params(("id" = String, Path, description = "Website UUID")),
    responses((status = 200, description = "Website integration diagnostics checklist"))
)]
async fn get_integration_diagnostics(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, PublisherError> {
    let diagnostics = state
        .publisher_service
        .get_integration_diagnostics(&principal, id)
        .await?;
    Ok(response::json(StatusCode::OK, diagnostics))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/integrations/{public_site_id}/sdk.js",
    tag = "public-integrations",
    params(("public_site_id" = String, Path, description = "Public website identifier (e.g. site_...)")),
    responses(
        (status = 200, description = "Read-only JavaScript loader bootstrap"),
        (status = 404, description = "Configuration not found")
    )
)]
async fn get_public_sdk_js(
    State(state): State<AppState>,
    Path(public_site_id): Path<String>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, PublisherError> {
    let base_url = infer_base_url(&headers);
    let script = state
        .publisher_service
        .render_public_sdk_script(&public_site_id, &base_url)
        .await?;
    Ok((
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            "application/javascript; charset=utf-8",
        )],
        script,
    ))
}

async fn list_placements(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, PublisherError> {
    let items = state
        .publisher_service
        .list_placements(&principal, id)
        .await?;
    Ok(response::json(StatusCode::OK, items))
}

async fn create_placement(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
    Json(body): Json<CreatePlacementRequest>,
) -> Result<impl IntoResponse, PublisherError> {
    let format = AdFormat::from_str_strict(&body.format)
        .map_err(|e| PublisherError::Validation(e.to_string()))?;
    let placement_type = body
        .placement_type
        .as_deref()
        .map(PlacementType::from_str_strict)
        .transpose()
        .map_err(|e| PublisherError::Validation(e.to_string()))?
        .unwrap_or(PlacementType::Custom);
    let created = state
        .publisher_service
        .create_placement(
            &principal,
            id,
            CreatePlacementInput {
                name: body.name,
                placement_type,
                format,
                width: body.width,
                height: body.height,
                responsive: body.responsive,
            },
        )
        .await?;
    Ok(response::json(StatusCode::CREATED, created))
}

async fn update_placement(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdatePlacementRequest>,
) -> Result<impl IntoResponse, PublisherError> {
    let format = body
        .format
        .as_deref()
        .map(AdFormat::from_str_strict)
        .transpose()
        .map_err(|e| PublisherError::Validation(e.to_string()))?;
    let placement_type = body
        .placement_type
        .as_deref()
        .map(PlacementType::from_str_strict)
        .transpose()
        .map_err(|e| PublisherError::Validation(e.to_string()))?;

    let updated = state
        .publisher_service
        .update_placement(
            &principal,
            id,
            UpdatePlacementInput {
                name: body.name,
                placement_type,
                format,
                width: body.width,
                height: body.height,
                responsive: body.responsive,
                status: body.status,
            },
        )
        .await?;
    Ok(response::json(StatusCode::OK, updated))
}

async fn delete_placement(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, PublisherError> {
    state
        .publisher_service
        .delete_placement(&principal, id)
        .await?;
    Ok(response::json(
        StatusCode::OK,
        DeleteResponse { deleted: true, id },
    ))
}

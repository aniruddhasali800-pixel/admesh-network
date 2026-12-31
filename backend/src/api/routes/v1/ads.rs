use crate::{
    api::{dto::responses::DeleteResponse, extractors::AuthenticatedPublisher, response},
    modules::creatives::{
        AdError, AdStatus, CreateBusinessAdInput, UpdateBusinessAdInput, max_ad_video_bytes,
    },
    state::AppState,
};
use axum::{
    Json, Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
    routing::{get, put},
};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CreateAdRequest {
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub destination_url: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateAdRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub destination_url: Option<String>,
    pub status: Option<AdStatus>,
}

pub fn router() -> Router<AppState> {
    let upload_limit = max_ad_video_bytes().saturating_add(1024 * 1024);
    Router::new()
        .route("/", get(list_ads).post(create_ad))
        .route("/{id}", get(get_ad).patch(update_ad).delete(delete_ad))
        .route(
            "/{id}/video",
            put(upload_ad_video).layer(DefaultBodyLimit::max(upload_limit)),
        )
}

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/serve", get(list_active_public_ads))
        .route("/{id}/video", get(stream_public_ad_video))
}

#[utoipa::path(
    get,
    path = "/api/v1/ads",
    tag = "ads",
    responses((status = 200, description = "List business owner video ads"))
)]
async fn list_ads(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
) -> Result<impl IntoResponse, AdError> {
    let items = state.ad_service.list_ads(principal.organization_id).await?;
    Ok(response::json(StatusCode::OK, items))
}

#[utoipa::path(
    post,
    path = "/api/v1/ads",
    tag = "ads",
    request_body = CreateAdRequest,
    responses((status = 201, description = "Create a new draft video ad"))
)]
async fn create_ad(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Json(body): Json<CreateAdRequest>,
) -> Result<impl IntoResponse, AdError> {
    let created = state
        .ad_service
        .create_ad(
            principal.organization_id,
            CreateBusinessAdInput {
                title: body.title,
                description: body.description,
                destination_url: body.destination_url,
            },
        )
        .await?;
    Ok(response::json(StatusCode::CREATED, created))
}

async fn get_ad(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AdError> {
    let ad = state
        .ad_service
        .get_ad(principal.organization_id, id)
        .await?;
    Ok(response::json(StatusCode::OK, ad))
}

async fn update_ad(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateAdRequest>,
) -> Result<impl IntoResponse, AdError> {
    let updated = state
        .ad_service
        .update_ad(
            principal.organization_id,
            id,
            UpdateBusinessAdInput {
                title: body.title,
                description: body.description,
                destination_url: body.destination_url,
                status: body.status,
            },
        )
        .await?;
    Ok(response::json(StatusCode::OK, updated))
}

async fn delete_ad(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AdError> {
    state
        .ad_service
        .delete_ad(principal.organization_id, id)
        .await?;
    Ok(response::json(
        StatusCode::OK,
        DeleteResponse { deleted: true, id },
    ))
}

#[utoipa::path(
    put,
    path = "/api/v1/ads/{id}/video",
    tag = "ads",
    params(("id" = String, Path, description = "Ad UUID")),
    request_body(content = Vec<u8>, description = "Raw MP4/WebM/MOV video binary", content_type = "application/octet-stream"),
    responses(
        (status = 200, description = "Upload raw MP4/WebM/MOV video for the ad"),
        (status = 413, description = "Video exceeds size limit"),
        (status = 415, description = "Unsupported or spoofed video format")
    )
)]
async fn upload_ad_video(
    State(state): State<AppState>,
    AuthenticatedPublisher(principal): AuthenticatedPublisher,
    Path(id): Path<Uuid>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<impl IntoResponse, AdError> {
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok());
    let original_name = headers.get("x-file-name").and_then(|v| v.to_str().ok());

    let updated = state
        .ad_service
        .upload_ad_video(
            principal.organization_id,
            id,
            &body,
            content_type,
            original_name,
        )
        .await?;
    Ok(response::json(StatusCode::OK, updated))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/ads/serve",
    tag = "public-ads",
    responses((status = 200, description = "List active video ads ready to display"))
)]
async fn list_active_public_ads(
    State(state): State<AppState>,
) -> Result<impl IntoResponse, AdError> {
    let ads = state.ad_service.list_active_public_ads().await?;
    Ok(response::json(StatusCode::OK, ads))
}

#[utoipa::path(
    get,
    path = "/api/v1/public/ads/{id}/video",
    tag = "public-ads",
    params(("id" = String, Path, description = "Ad UUID")),
    responses(
        (status = 200, description = "Stream uploaded ad video"),
        (status = 404, description = "Ad video not found")
    )
)]
async fn stream_public_ad_video(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AdError> {
    let (content_type, bytes) = state.ad_service.get_public_video(id).await?;
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".to_string()),
            (header::CACHE_CONTROL, "public, max-age=3600".to_string()),
        ],
        bytes,
    ))
}

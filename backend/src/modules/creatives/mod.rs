use crate::utils::{crypto::sha256_bytes, http_client::validate_public_url_syntax};
use anyhow::{Context, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use std::{collections::HashMap, path::PathBuf, sync::Arc};
use thiserror::Error;
use tokio::sync::RwLock;
use url::Url;
use uuid::Uuid;

pub const DEFAULT_MAX_AD_VIDEO_BYTES: usize = 25 * 1024 * 1024; // 25 MiB

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdStatus {
    Draft,
    Ready,
    Active,
    Paused,
}

impl AdStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Ready => "ready",
            Self::Active => "active",
            Self::Paused => "paused",
        }
    }

    pub fn from_db_str(raw: &str) -> Self {
        match raw {
            "ready" => Self::Ready,
            "active" => Self::Active,
            "paused" => Self::Paused,
            _ => Self::Draft,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BusinessAdRecord {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub title: String,
    pub description: String,
    pub destination_url: String,
    pub format: String,
    pub status: AdStatus,
    #[serde(skip_serializing)]
    pub video_storage_key: Option<String>,
    pub video_content_type: Option<String>,
    pub video_original_name: Option<String>,
    pub video_size_bytes: Option<i64>,
    #[serde(skip_serializing)]
    pub video_sha256: Option<Vec<u8>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl BusinessAdRecord {
    pub fn has_video(&self) -> bool {
        self.video_storage_key.is_some()
    }

    pub fn to_view(&self) -> BusinessAdView {
        BusinessAdView {
            id: self.id,
            organization_id: self.organization_id,
            title: self.title.clone(),
            description: self.description.clone(),
            destination_url: self.destination_url.clone(),
            format: self.format.clone(),
            status: self.status,
            has_video: self.has_video(),
            video_url: self
                .has_video()
                .then(|| format!("/api/v1/public/ads/{}/video", self.id)),
            video_content_type: self.video_content_type.clone(),
            video_original_name: self.video_original_name.clone(),
            video_size_bytes: self.video_size_bytes,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BusinessAdView {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub title: String,
    pub description: String,
    pub destination_url: String,
    pub format: String,
    pub status: AdStatus,
    pub has_video: bool,
    pub video_url: Option<String>,
    pub video_content_type: Option<String>,
    pub video_original_name: Option<String>,
    pub video_size_bytes: Option<i64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublicServedAd {
    pub id: Uuid,
    pub title: String,
    pub description: String,
    pub destination_url: String,
    pub format: String,
    pub video_url: String,
    pub video_content_type: String,
}

#[derive(Clone, Debug)]
pub struct CreateBusinessAdInput {
    pub title: String,
    pub description: String,
    pub destination_url: String,
}

#[derive(Clone, Debug, Default)]
pub struct UpdateBusinessAdInput {
    pub title: Option<String>,
    pub description: Option<String>,
    pub destination_url: Option<String>,
    pub status: Option<AdStatus>,
}

#[derive(Debug, Error)]
pub enum AdError {
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    PayloadTooLarge(String),
    #[error("{0}")]
    UnsupportedMediaType(String),
    #[error("{0}")]
    NotFound(String),
    #[error("Internal ad store error: {0}")]
    Internal(#[from] anyhow::Error),
}

pub fn max_ad_video_bytes() -> usize {
    std::env::var("MAX_AD_VIDEO_BYTES")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&n| (1024..=200 * 1024 * 1024).contains(&n))
        .unwrap_or(DEFAULT_MAX_AD_VIDEO_BYTES)
}

pub fn validate_ad_fields(
    title: &str,
    description: &str,
    destination_url: &str,
) -> Result<(), AdError> {
    let clean_title = title.trim();
    if clean_title.is_empty() || clean_title.len() > 120 {
        return Err(AdError::Validation(
            "ad title must be between 1 and 120 characters".into(),
        ));
    }
    if description.trim().len() > 500 {
        return Err(AdError::Validation(
            "ad description must be at most 500 characters".into(),
        ));
    }
    let parsed = Url::parse(destination_url.trim())
        .map_err(|_| AdError::Validation("destination_url must be a valid http(s) URL".into()))?;
    validate_public_url_syntax(&parsed)
        .map_err(|e| AdError::Validation(format!("invalid destination_url: {e}")))?;
    Ok(())
}

/// Validates uploaded video bytes using magic-byte container signatures rather than trusting headers or extensions.
/// Returns `(canonical_mime_type, file_extension)`.
pub fn sniff_video_content_type(
    bytes: &[u8],
    declared_mime: Option<&str>,
) -> Result<(&'static str, &'static str), AdError> {
    if bytes.is_empty() {
        return Err(AdError::Validation("uploaded video file is empty".into()));
    }
    if bytes.len() < 12 {
        return Err(AdError::UnsupportedMediaType(
            "file is too small to be a valid MP4, WebM, or MOV video".into(),
        ));
    }

    // WebM / Matroska EBML magic bytes: 1A 45 DF A3
    if bytes.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        return Ok(("video/webm", "webm"));
    }

    // ISO BMFF (MP4 / QuickTime MOV): bytes [4..8] == "ftyp"
    if &bytes[4..8] == b"ftyp" {
        let major_brand = &bytes[8..12];
        let is_qt = major_brand == b"qt  "
            || declared_mime
                .map(|m| m.to_ascii_lowercase().starts_with("video/quicktime"))
                .unwrap_or(false);
        if is_qt {
            return Ok(("video/quicktime", "mov"));
        }
        return Ok(("video/mp4", "mp4"));
    }

    Err(AdError::UnsupportedMediaType(
        "only valid MP4, WebM, or QuickTime (MOV) video files are supported".into(),
    ))
}

pub fn sanitize_original_filename(raw: Option<&str>) -> Option<String> {
    let raw = raw?.trim();
    if raw.is_empty() {
        return None;
    }
    let basename = raw.rsplit(['/', '\\']).next().unwrap_or(raw);
    let cleaned: String = basename
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' '))
        .take(120)
        .collect();
    let trimmed = cleaned.trim().to_string();
    (!trimmed.is_empty()).then_some(trimmed)
}

#[async_trait]
pub trait AdVideoStorage: Send + Sync {
    async fn put_video(&self, key: &str, bytes: &[u8]) -> Result<(), AdError>;
    async fn get_video(&self, key: &str) -> Result<Option<Vec<u8>>, AdError>;
    async fn delete_video(&self, key: &str) -> Result<(), AdError>;
}

/// Safe local disk storage for uploaded ad videos. All keys are validated to prevent path traversal.
pub struct LocalDiskAdVideoStorage {
    root: PathBuf,
}

impl LocalDiskAdVideoStorage {
    pub fn from_env() -> Self {
        let dir = std::env::var("AD_VIDEO_STORAGE_DIR")
            .unwrap_or_else(|_| "./data/ad-videos".to_string());
        Self {
            root: PathBuf::from(dir),
        }
    }

    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn resolve_safe_path(&self, key: &str) -> Result<PathBuf, AdError> {
        if key.is_empty()
            || key.contains('/')
            || key.contains('\\')
            || key.contains("..")
            || !key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        {
            return Err(AdError::Validation("invalid video storage key".into()));
        }
        Ok(self.root.join(key))
    }
}

#[async_trait]
impl AdVideoStorage for LocalDiskAdVideoStorage {
    async fn put_video(&self, key: &str, bytes: &[u8]) -> Result<(), AdError> {
        let path = self.resolve_safe_path(key)?;
        tokio::fs::create_dir_all(&self.root)
            .await
            .context("create ad video storage directory")
            .map_err(AdError::Internal)?;
        tokio::fs::write(&path, bytes)
            .await
            .context("write ad video file")
            .map_err(AdError::Internal)?;
        Ok(())
    }

    async fn get_video(&self, key: &str) -> Result<Option<Vec<u8>>, AdError> {
        let path = self.resolve_safe_path(key)?;
        match tokio::fs::read(&path).await {
            Ok(data) => Ok(Some(data)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(AdError::Internal(anyhow::Error::new(err))),
        }
    }

    async fn delete_video(&self, key: &str) -> Result<(), AdError> {
        let path = self.resolve_safe_path(key)?;
        match tokio::fs::remove_file(&path).await {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(AdError::Internal(anyhow::Error::new(err))),
        }
    }
}

/// In-memory video storage used in automated tests.
#[derive(Clone, Default)]
pub struct InMemoryAdVideoStorage {
    blobs: Arc<RwLock<HashMap<String, Vec<u8>>>>,
}

#[async_trait]
impl AdVideoStorage for InMemoryAdVideoStorage {
    async fn put_video(&self, key: &str, bytes: &[u8]) -> Result<(), AdError> {
        self.blobs
            .write()
            .await
            .insert(key.to_string(), bytes.to_vec());
        Ok(())
    }

    async fn get_video(&self, key: &str) -> Result<Option<Vec<u8>>, AdError> {
        Ok(self.blobs.read().await.get(key).cloned())
    }

    async fn delete_video(&self, key: &str) -> Result<(), AdError> {
        self.blobs.write().await.remove(key);
        Ok(())
    }
}

#[async_trait]
pub trait BusinessAdRepository: Send + Sync {
    async fn list_ads(&self, organization_id: Uuid) -> Result<Vec<BusinessAdRecord>, AdError>;
    async fn get_ad(
        &self,
        organization_id: Uuid,
        ad_id: Uuid,
    ) -> Result<Option<BusinessAdRecord>, AdError>;
    async fn get_public_ad(&self, ad_id: Uuid) -> Result<Option<BusinessAdRecord>, AdError>;
    async fn list_active_public_ads(&self) -> Result<Vec<BusinessAdRecord>, AdError>;
    async fn create_ad(&self, record: BusinessAdRecord) -> Result<BusinessAdRecord, AdError>;
    async fn update_ad(&self, record: BusinessAdRecord) -> Result<BusinessAdRecord, AdError>;
    async fn delete_ad(
        &self,
        organization_id: Uuid,
        ad_id: Uuid,
    ) -> Result<Option<BusinessAdRecord>, AdError>;
}

#[derive(Clone, Default)]
pub struct InMemoryBusinessAdRepository {
    ads: Arc<RwLock<HashMap<Uuid, BusinessAdRecord>>>,
}

impl InMemoryBusinessAdRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl BusinessAdRepository for InMemoryBusinessAdRepository {
    async fn list_ads(&self, organization_id: Uuid) -> Result<Vec<BusinessAdRecord>, AdError> {
        let guard = self.ads.read().await;
        let mut items: Vec<BusinessAdRecord> = guard
            .values()
            .filter(|a| a.organization_id == organization_id)
            .cloned()
            .collect();
        items.sort_by_key(|a| std::cmp::Reverse(a.created_at));
        Ok(items)
    }

    async fn get_ad(
        &self,
        organization_id: Uuid,
        ad_id: Uuid,
    ) -> Result<Option<BusinessAdRecord>, AdError> {
        let guard = self.ads.read().await;
        Ok(guard
            .get(&ad_id)
            .filter(|a| a.organization_id == organization_id)
            .cloned())
    }

    async fn get_public_ad(&self, ad_id: Uuid) -> Result<Option<BusinessAdRecord>, AdError> {
        Ok(self.ads.read().await.get(&ad_id).cloned())
    }

    async fn list_active_public_ads(&self) -> Result<Vec<BusinessAdRecord>, AdError> {
        let guard = self.ads.read().await;
        let mut items: Vec<BusinessAdRecord> = guard
            .values()
            .filter(|a| a.status == AdStatus::Active && a.video_storage_key.is_some())
            .cloned()
            .collect();
        items.sort_by_key(|a| std::cmp::Reverse(a.updated_at));
        Ok(items)
    }

    async fn create_ad(&self, record: BusinessAdRecord) -> Result<BusinessAdRecord, AdError> {
        self.ads.write().await.insert(record.id, record.clone());
        Ok(record)
    }

    async fn update_ad(&self, record: BusinessAdRecord) -> Result<BusinessAdRecord, AdError> {
        self.ads.write().await.insert(record.id, record.clone());
        Ok(record)
    }

    async fn delete_ad(
        &self,
        organization_id: Uuid,
        ad_id: Uuid,
    ) -> Result<Option<BusinessAdRecord>, AdError> {
        let mut guard = self.ads.write().await;
        if guard
            .get(&ad_id)
            .is_some_and(|a| a.organization_id == organization_id)
        {
            Ok(guard.remove(&ad_id))
        } else {
            Ok(None)
        }
    }
}

pub struct PostgresBusinessAdRepository {
    pool: PgPool,
}

impl PostgresBusinessAdRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    fn map_err(err: sqlx::Error) -> AdError {
        AdError::Internal(anyhow::Error::new(err))
    }

    fn row_to_record(row: &sqlx::postgres::PgRow) -> Result<BusinessAdRecord, AdError> {
        let status_raw: String = row.try_get("status").map_err(Self::map_err)?;
        Ok(BusinessAdRecord {
            id: row.try_get("id").map_err(Self::map_err)?,
            organization_id: row.try_get("organization_id").map_err(Self::map_err)?,
            title: row.try_get("title").map_err(Self::map_err)?,
            description: row.try_get("description").map_err(Self::map_err)?,
            destination_url: row.try_get("destination_url").map_err(Self::map_err)?,
            format: row.try_get("format").map_err(Self::map_err)?,
            status: AdStatus::from_db_str(&status_raw),
            video_storage_key: row.try_get("video_storage_key").map_err(Self::map_err)?,
            video_content_type: row.try_get("video_content_type").map_err(Self::map_err)?,
            video_original_name: row.try_get("video_original_name").map_err(Self::map_err)?,
            video_size_bytes: row.try_get("video_size_bytes").map_err(Self::map_err)?,
            video_sha256: row.try_get("video_sha256").map_err(Self::map_err)?,
            created_at: row.try_get("created_at").map_err(Self::map_err)?,
            updated_at: row.try_get("updated_at").map_err(Self::map_err)?,
        })
    }
}

#[async_trait]
impl BusinessAdRepository for PostgresBusinessAdRepository {
    async fn list_ads(&self, organization_id: Uuid) -> Result<Vec<BusinessAdRecord>, AdError> {
        let rows = sqlx::query(
            "SELECT id, organization_id, title, description, destination_url, format, status,
                video_storage_key, video_content_type, video_original_name, video_size_bytes,
                video_sha256, created_at, updated_at
             FROM business_ads WHERE organization_id = $1 ORDER BY created_at DESC",
        )
        .bind(organization_id)
        .fetch_all(&self.pool)
        .await
        .map_err(Self::map_err)?;

        rows.iter().map(Self::row_to_record).collect()
    }

    async fn get_ad(
        &self,
        organization_id: Uuid,
        ad_id: Uuid,
    ) -> Result<Option<BusinessAdRecord>, AdError> {
        let row = sqlx::query(
            "SELECT id, organization_id, title, description, destination_url, format, status,
                video_storage_key, video_content_type, video_original_name, video_size_bytes,
                video_sha256, created_at, updated_at
             FROM business_ads WHERE id = $1 AND organization_id = $2",
        )
        .bind(ad_id)
        .bind(organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_err)?;

        row.as_ref().map(Self::row_to_record).transpose()
    }

    async fn get_public_ad(&self, ad_id: Uuid) -> Result<Option<BusinessAdRecord>, AdError> {
        let row = sqlx::query(
            "SELECT id, organization_id, title, description, destination_url, format, status,
                video_storage_key, video_content_type, video_original_name, video_size_bytes,
                video_sha256, created_at, updated_at
             FROM business_ads WHERE id = $1",
        )
        .bind(ad_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_err)?;

        row.as_ref().map(Self::row_to_record).transpose()
    }

    async fn list_active_public_ads(&self) -> Result<Vec<BusinessAdRecord>, AdError> {
        let rows = sqlx::query(
            "SELECT id, organization_id, title, description, destination_url, format, status,
                video_storage_key, video_content_type, video_original_name, video_size_bytes,
                video_sha256, created_at, updated_at
             FROM business_ads
             WHERE status = 'active' AND video_storage_key IS NOT NULL
             ORDER BY updated_at DESC LIMIT 25",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(Self::map_err)?;

        rows.iter().map(Self::row_to_record).collect()
    }

    async fn create_ad(&self, record: BusinessAdRecord) -> Result<BusinessAdRecord, AdError> {
        let clerk_org_id = format!("org_{}", record.organization_id);
        sqlx::query(
            "INSERT INTO organizations (id, clerk_organization_id, name) VALUES ($1, $2, $3) ON CONFLICT (id) DO NOTHING",
        )
        .bind(record.organization_id)
        .bind(clerk_org_id)
        .bind("Advertiser Workspace")
        .execute(&self.pool)
        .await
        .map_err(Self::map_err)?;

        let row = sqlx::query(
            "INSERT INTO business_ads (
                id, organization_id, title, description, destination_url, format, status,
                video_storage_key, video_content_type, video_original_name, video_size_bytes,
                video_sha256, created_at, updated_at
             ) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14)
             RETURNING id, organization_id, title, description, destination_url, format, status,
                video_storage_key, video_content_type, video_original_name, video_size_bytes,
                video_sha256, created_at, updated_at",
        )
        .bind(record.id)
        .bind(record.organization_id)
        .bind(record.title)
        .bind(record.description)
        .bind(record.destination_url)
        .bind(record.format)
        .bind(record.status.as_str())
        .bind(record.video_storage_key)
        .bind(record.video_content_type)
        .bind(record.video_original_name)
        .bind(record.video_size_bytes)
        .bind(record.video_sha256)
        .bind(record.created_at)
        .bind(record.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(Self::map_err)?;

        Self::row_to_record(&row)
    }

    async fn update_ad(&self, record: BusinessAdRecord) -> Result<BusinessAdRecord, AdError> {
        let row = sqlx::query(
            "UPDATE business_ads
             SET title = $3, description = $4, destination_url = $5, status = $6,
                 video_storage_key = $7, video_content_type = $8, video_original_name = $9,
                 video_size_bytes = $10, video_sha256 = $11, updated_at = now()
             WHERE id = $1 AND organization_id = $2
             RETURNING id, organization_id, title, description, destination_url, format, status,
                video_storage_key, video_content_type, video_original_name, video_size_bytes,
                video_sha256, created_at, updated_at",
        )
        .bind(record.id)
        .bind(record.organization_id)
        .bind(record.title)
        .bind(record.description)
        .bind(record.destination_url)
        .bind(record.status.as_str())
        .bind(record.video_storage_key)
        .bind(record.video_content_type)
        .bind(record.video_original_name)
        .bind(record.video_size_bytes)
        .bind(record.video_sha256)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_err)?
        .ok_or_else(|| AdError::NotFound("ad not found".into()))?;

        Self::row_to_record(&row)
    }

    async fn delete_ad(
        &self,
        organization_id: Uuid,
        ad_id: Uuid,
    ) -> Result<Option<BusinessAdRecord>, AdError> {
        let row = sqlx::query(
            "DELETE FROM business_ads WHERE id = $1 AND organization_id = $2
             RETURNING id, organization_id, title, description, destination_url, format, status,
                video_storage_key, video_content_type, video_original_name, video_size_bytes,
                video_sha256, created_at, updated_at",
        )
        .bind(ad_id)
        .bind(organization_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(Self::map_err)?;

        row.as_ref().map(Self::row_to_record).transpose()
    }
}

#[derive(Clone)]
pub struct BusinessAdService {
    repo: Arc<dyn BusinessAdRepository>,
    storage: Arc<dyn AdVideoStorage>,
    max_video_bytes: usize,
}

impl BusinessAdService {
    pub fn new(repo: Arc<dyn BusinessAdRepository>, storage: Arc<dyn AdVideoStorage>) -> Self {
        Self {
            repo,
            storage,
            max_video_bytes: max_ad_video_bytes(),
        }
    }

    pub fn with_max_bytes(
        repo: Arc<dyn BusinessAdRepository>,
        storage: Arc<dyn AdVideoStorage>,
        max_video_bytes: usize,
    ) -> Self {
        Self {
            repo,
            storage,
            max_video_bytes,
        }
    }

    pub async fn list_ads(&self, organization_id: Uuid) -> Result<Vec<BusinessAdView>, AdError> {
        let items = self.repo.list_ads(organization_id).await?;
        Ok(items.iter().map(BusinessAdRecord::to_view).collect())
    }

    pub async fn get_ad(
        &self,
        organization_id: Uuid,
        ad_id: Uuid,
    ) -> Result<BusinessAdView, AdError> {
        let ad = self
            .repo
            .get_ad(organization_id, ad_id)
            .await?
            .ok_or_else(|| AdError::NotFound("ad not found".into()))?;
        Ok(ad.to_view())
    }

    pub async fn create_ad(
        &self,
        organization_id: Uuid,
        input: CreateBusinessAdInput,
    ) -> Result<BusinessAdView, AdError> {
        validate_ad_fields(&input.title, &input.description, &input.destination_url)?;
        let now = Utc::now();
        let record = BusinessAdRecord {
            id: Uuid::new_v4(),
            organization_id,
            title: input.title.trim().to_string(),
            description: input.description.trim().to_string(),
            destination_url: input.destination_url.trim().to_string(),
            format: "video".to_string(),
            status: AdStatus::Draft,
            video_storage_key: None,
            video_content_type: None,
            video_original_name: None,
            video_size_bytes: None,
            video_sha256: None,
            created_at: now,
            updated_at: now,
        };
        let saved = self.repo.create_ad(record).await?;
        Ok(saved.to_view())
    }

    pub async fn upload_ad_video(
        &self,
        organization_id: Uuid,
        ad_id: Uuid,
        bytes: &[u8],
        declared_mime: Option<&str>,
        original_name: Option<&str>,
    ) -> Result<BusinessAdView, AdError> {
        let mut ad = self
            .repo
            .get_ad(organization_id, ad_id)
            .await?
            .ok_or_else(|| AdError::NotFound("ad not found".into()))?;

        if bytes.len() > self.max_video_bytes {
            return Err(AdError::PayloadTooLarge(format!(
                "video file exceeds maximum allowed size of {} MB",
                self.max_video_bytes / (1024 * 1024)
            )));
        }

        let (canonical_mime, ext) = sniff_video_content_type(bytes, declared_mime)?;
        let digest = sha256_bytes(bytes).to_vec();
        let new_key = format!("{}-{}.{}", ad.id, Uuid::new_v4().simple(), ext);

        self.storage.put_video(&new_key, bytes).await?;

        let old_key = ad.video_storage_key.replace(new_key);
        ad.video_content_type = Some(canonical_mime.to_string());
        ad.video_original_name = sanitize_original_filename(original_name);
        ad.video_size_bytes = Some(bytes.len() as i64);
        ad.video_sha256 = Some(digest);
        if ad.status == AdStatus::Draft {
            ad.status = AdStatus::Ready;
        }
        ad.updated_at = Utc::now();

        let saved = self.repo.update_ad(ad).await?;
        if let Some(prev) = old_key {
            let _ = self.storage.delete_video(&prev).await;
        }
        Ok(saved.to_view())
    }

    pub async fn update_ad(
        &self,
        organization_id: Uuid,
        ad_id: Uuid,
        input: UpdateBusinessAdInput,
    ) -> Result<BusinessAdView, AdError> {
        let mut ad = self
            .repo
            .get_ad(organization_id, ad_id)
            .await?
            .ok_or_else(|| AdError::NotFound("ad not found".into()))?;

        if let Some(title) = input.title {
            ad.title = title.trim().to_string();
        }
        if let Some(desc) = input.description {
            ad.description = desc.trim().to_string();
        }
        if let Some(dest) = input.destination_url {
            ad.destination_url = dest.trim().to_string();
        }
        validate_ad_fields(&ad.title, &ad.description, &ad.destination_url)?;

        if let Some(next_status) = input.status {
            if matches!(next_status, AdStatus::Active | AdStatus::Ready) && !ad.has_video() {
                return Err(AdError::Validation(
                    "upload a video file before marking this ad ready or active".into(),
                ));
            }
            ad.status = next_status;
        }

        ad.updated_at = Utc::now();
        let saved = self.repo.update_ad(ad).await?;
        Ok(saved.to_view())
    }

    pub async fn delete_ad(&self, organization_id: Uuid, ad_id: Uuid) -> Result<(), AdError> {
        let removed = self
            .repo
            .delete_ad(organization_id, ad_id)
            .await?
            .ok_or_else(|| AdError::NotFound("ad not found".into()))?;
        if let Some(key) = removed.video_storage_key {
            let _ = self.storage.delete_video(&key).await;
        }
        Ok(())
    }

    pub async fn get_public_video(&self, ad_id: Uuid) -> Result<(String, Vec<u8>), AdError> {
        let ad = self
            .repo
            .get_public_ad(ad_id)
            .await?
            .ok_or_else(|| AdError::NotFound("ad video not found".into()))?;
        let key = ad
            .video_storage_key
            .ok_or_else(|| AdError::NotFound("ad has no uploaded video yet".into()))?;
        let content_type = ad
            .video_content_type
            .unwrap_or_else(|| "video/mp4".to_string());
        let bytes = self
            .storage
            .get_video(&key)
            .await?
            .ok_or_else(|| AdError::NotFound("ad video file is missing".into()))?;
        Ok((content_type, bytes))
    }

    pub async fn list_active_public_ads(&self) -> Result<Vec<PublicServedAd>, AdError> {
        let items = self.repo.list_active_public_ads().await?;
        Ok(items
            .into_iter()
            .filter_map(|ad| {
                ad.video_storage_key.as_ref()?;
                Some(PublicServedAd {
                    id: ad.id,
                    title: ad.title,
                    description: ad.description,
                    destination_url: ad.destination_url,
                    format: ad.format,
                    video_url: format!("/api/v1/public/ads/{}/video", ad.id),
                    video_content_type: ad
                        .video_content_type
                        .unwrap_or_else(|| "video/mp4".to_string()),
                })
            })
            .collect())
    }
}

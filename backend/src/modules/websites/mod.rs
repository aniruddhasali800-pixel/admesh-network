use crate::modules::placements::{
    AdFormat, PlacementRecord, PlacementStatus, PlacementType, SUPPORTED_AD_FORMATS,
};
use anyhow::{Result, bail};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebsiteStatus {
    PendingVerification,
    Verified,
    Suspended,
    Archived,
}

impl WebsiteStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PendingVerification => "pending_verification",
            Self::Verified => "verified",
            Self::Suspended => "suspended",
            Self::Archived => "archived",
        }
    }

    pub fn from_db_str(raw: &str) -> Self {
        match raw {
            "verified" | "active" => Self::Verified,
            "suspended" => Self::Suspended,
            "archived" => Self::Archived,
            _ => Self::PendingVerification,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationStatus {
    NotConfigured,
    PendingDomainVerification,
    ReadyForSdkIntegration,
}

impl IntegrationStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotConfigured => "not_configured",
            Self::PendingDomainVerification => "pending_domain_verification",
            Self::ReadyForSdkIntegration => "ready_for_sdk_integration",
        }
    }

    pub fn from_db_str(raw: &str) -> Self {
        match raw {
            "pending_domain_verification" => Self::PendingDomainVerification,
            "ready_for_sdk_integration" => Self::ReadyForSdkIntegration,
            _ => Self::NotConfigured,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebsiteRecord {
    pub id: Uuid,
    pub public_site_id: String,
    pub organization_id: Uuid,
    pub publisher_id: Uuid,
    pub name: String,
    pub domain: String,
    pub canonical_url: String,
    pub category: String,
    pub description: String,
    pub country: String,
    pub language: String,
    pub status: WebsiteStatus,
    pub integration_status: IntegrationStatus,
    pub config_version: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlacementConfigEntry {
    pub id: Uuid,
    pub name: String,
    pub placement_type: PlacementType,
    pub format: AdFormat,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub responsive: bool,
    pub status: PlacementStatus,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebsiteIntegrationConfig {
    pub enabled: bool,
    #[serde(rename = "type")]
    pub integration_type: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebsiteFeatureFlags {
    pub website_ads: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebsiteConfig {
    pub schema_version: String,
    pub publisher_id: Uuid,
    pub website_id: Uuid,
    pub public_site_id: String,
    pub domain: String,
    pub integration: WebsiteIntegrationConfig,
    pub integration_status: IntegrationStatus,
    pub ad_delivery_enabled: bool,
    pub features: WebsiteFeatureFlags,
    pub enabled_features: Vec<String>,
    pub placements: Vec<PlacementConfigEntry>,
    pub supported_formats: Vec<String>,
    pub config_version: i32,
}

#[derive(Clone, Debug)]
pub struct CreateWebsiteInput {
    pub name: String,
    pub domain: String,
    pub category: String,
    pub description: String,
    pub country: String,
    pub language: String,
}

#[derive(Clone, Debug, Default)]
pub struct UpdateWebsiteInput {
    pub name: Option<String>,
    pub domain: Option<String>,
    pub category: Option<String>,
    pub description: Option<String>,
    pub country: Option<String>,
    pub language: Option<String>,
    pub status: Option<WebsiteStatus>,
}

pub fn validate_website_fields(name: &str, category: &str, language: &str) -> Result<()> {
    if name.trim().is_empty() || name.trim().len() > 120 {
        bail!("website name must be between 1 and 120 characters");
    }
    if category.trim().is_empty() || category.trim().len() > 80 {
        bail!("website category must not be empty");
    }
    if language.trim().is_empty() || language.trim().len() > 40 {
        bail!("website language must not be empty");
    }
    Ok(())
}

/// Builds a database-backed website configuration without hardcoding IDs or claiming live delivery.
pub fn build_website_config(
    website: &WebsiteRecord,
    placements: &[PlacementRecord],
) -> WebsiteConfig {
    let enabled_placements: Vec<PlacementConfigEntry> = placements
        .iter()
        .filter(|p| p.status == PlacementStatus::Enabled)
        .map(|p| PlacementConfigEntry {
            id: p.id,
            name: p.name.clone(),
            placement_type: p.placement_type,
            format: p.format,
            width: p.width,
            height: p.height,
            responsive: p.responsive,
            status: p.status,
        })
        .collect();

    let is_verified = website.status == WebsiteStatus::Verified;
    let integration_status = if !is_verified {
        IntegrationStatus::PendingDomainVerification
    } else if enabled_placements.is_empty() {
        IntegrationStatus::NotConfigured
    } else {
        IntegrationStatus::ReadyForSdkIntegration
    };

    let mut enabled_features = vec!["website_management".to_string()];
    if is_verified {
        enabled_features.push("domain_verified".to_string());
    }
    if !enabled_placements.is_empty() {
        enabled_features.push("placements_configured".to_string());
    }

    WebsiteConfig {
        schema_version: "1.0".to_string(),
        publisher_id: website.publisher_id,
        website_id: website.id,
        public_site_id: website.public_site_id.clone(),
        domain: website.domain.clone(),
        integration: WebsiteIntegrationConfig {
            enabled: is_verified && !enabled_placements.is_empty(),
            integration_type: "javascript".to_string(),
        },
        integration_status,
        ad_delivery_enabled: false,
        features: WebsiteFeatureFlags {
            website_ads: is_verified,
        },
        enabled_features,
        placements: enabled_placements,
        supported_formats: SUPPORTED_AD_FORMATS
            .iter()
            .map(|s| (*s).to_string())
            .collect(),
        config_version: website.config_version,
    }
}

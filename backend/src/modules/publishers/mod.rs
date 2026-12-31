pub mod repository;
pub mod service;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PublisherStatus {
    PendingReview,
    Active,
    Suspended,
}

impl PublisherStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PendingReview => "pending_review",
            Self::Active => "active",
            Self::Suspended => "suspended",
        }
    }

    pub fn from_db_str(raw: &str) -> Self {
        match raw {
            "active" => Self::Active,
            "suspended" => Self::Suspended,
            _ => Self::PendingReview,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PublisherSettings {
    #[serde(default)]
    pub default_currency: Option<String>,
    #[serde(default)]
    pub auto_verify_retry: bool,
    #[serde(default)]
    pub email_notifications: bool,
    #[serde(default)]
    pub webhook_url: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublisherProfile {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub display_name: String,
    pub contact_email: Option<String>,
    pub country: String,
    pub status: PublisherStatus,
    pub settings: PublisherSettings,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Default)]
pub struct UpdatePublisherProfileInput {
    pub display_name: Option<String>,
    pub contact_email: Option<Option<String>>,
    pub country: Option<String>,
    pub status: Option<PublisherStatus>,
    pub settings: Option<PublisherSettings>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub actor_user_id: Option<Uuid>,
    pub action: String,
    pub resource_type: String,
    pub resource_id: Option<String>,
    pub detail: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Error)]
pub enum PublisherError {
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Conflict(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("{0}")]
    ChallengeExpired(String),
    #[error("Internal publisher store error: {0}")]
    Internal(#[from] anyhow::Error),
}

use anyhow::{Result, bail};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const SUPPORTED_AD_FORMATS: &[&str] = &[
    "banner",
    "image",
    "native",
    "video",
    "in_feed",
    "responsive",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlacementType {
    ArticleTop,
    ArticleBottom,
    Sidebar,
    HeaderBanner,
    FooterBanner,
    BetweenArticleSections,
    Custom,
}

impl PlacementType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ArticleTop => "article_top",
            Self::ArticleBottom => "article_bottom",
            Self::Sidebar => "sidebar",
            Self::HeaderBanner => "header_banner",
            Self::FooterBanner => "footer_banner",
            Self::BetweenArticleSections => "between_article_sections",
            Self::Custom => "custom",
        }
    }

    pub fn from_str_strict(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "article_top" | "article-top" => Ok(Self::ArticleTop),
            "article_bottom" | "article-bottom" => Ok(Self::ArticleBottom),
            "sidebar" => Ok(Self::Sidebar),
            "header_banner" | "header-banner" => Ok(Self::HeaderBanner),
            "footer_banner" | "footer-banner" => Ok(Self::FooterBanner),
            "between_article_sections" | "between-article-sections" => {
                Ok(Self::BetweenArticleSections)
            }
            "custom" => Ok(Self::Custom),
            other => bail!(
                "unsupported placement_type '{other}'; supported types: article_top, article_bottom, sidebar, header_banner, footer_banner, between_article_sections, custom"
            ),
        }
    }

    pub fn from_db_str(raw: &str) -> Self {
        Self::from_str_strict(raw).unwrap_or(Self::Custom)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdFormat {
    Banner,
    Image,
    Native,
    Video,
    InFeed,
    Responsive,
}

impl AdFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Banner => "banner",
            Self::Image => "image",
            Self::Native => "native",
            Self::Video => "video",
            Self::InFeed => "in_feed",
            Self::Responsive => "responsive",
        }
    }

    pub fn from_str_strict(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "banner" => Ok(Self::Banner),
            "image" => Ok(Self::Image),
            "native" => Ok(Self::Native),
            "video" => Ok(Self::Video),
            "in_feed" | "in-feed" => Ok(Self::InFeed),
            "responsive" => Ok(Self::Responsive),
            other => bail!(
                "unsupported ad format '{other}'; supported formats: banner, image, native, video, in_feed, responsive"
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlacementStatus {
    Enabled,
    Disabled,
    PendingReview,
}

impl PlacementStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
            Self::PendingReview => "pending_review",
        }
    }

    pub fn from_db_str(raw: &str) -> Self {
        match raw {
            "enabled" | "active" => Self::Enabled,
            "disabled" | "paused" => Self::Disabled,
            _ => Self::PendingReview,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlacementRecord {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub website_id: Uuid,
    pub name: String,
    pub placement_type: PlacementType,
    pub format: AdFormat,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub responsive: bool,
    pub status: PlacementStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug)]
pub struct CreatePlacementInput {
    pub name: String,
    pub placement_type: PlacementType,
    pub format: AdFormat,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub responsive: bool,
}

#[derive(Clone, Debug, Default)]
pub struct UpdatePlacementInput {
    pub name: Option<String>,
    pub placement_type: Option<PlacementType>,
    pub format: Option<AdFormat>,
    pub width: Option<Option<i32>>,
    pub height: Option<Option<i32>>,
    pub responsive: Option<bool>,
    pub status: Option<PlacementStatus>,
}

pub fn validate_placement_input(
    name: &str,
    format: AdFormat,
    width: Option<i32>,
    height: Option<i32>,
    responsive: bool,
) -> Result<()> {
    if name.trim().is_empty() || name.trim().len() > 120 {
        bail!("placement name must be between 1 and 120 characters");
    }

    if let Some(w) = width
        && !(50..=4096).contains(&w)
    {
        bail!("placement width must be between 50 and 4096 pixels");
    }
    if let Some(h) = height
        && !(50..=4096).contains(&h)
    {
        bail!("placement height must be between 50 and 4096 pixels");
    }

    if !responsive && format != AdFormat::Responsive && (width.is_none() || height.is_none()) {
        bail!("non-responsive placements must specify both width and height");
    }

    Ok(())
}

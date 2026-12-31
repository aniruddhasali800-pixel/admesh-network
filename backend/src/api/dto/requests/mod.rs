use crate::modules::{
    domains::VerificationMethod,
    placements::PlacementStatus,
    publishers::{PublisherSettings, PublisherStatus},
    websites::WebsiteStatus,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdatePublisherProfileRequest {
    pub display_name: Option<String>,
    pub contact_email: Option<Option<String>>,
    pub country: Option<String>,
    pub status: Option<PublisherStatus>,
    pub settings: Option<PublisherSettings>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateWebsiteRequest {
    pub name: String,
    pub domain: String,
    pub category: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub country: String,
    pub language: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateWebsiteRequest {
    pub name: Option<String>,
    pub domain: Option<String>,
    pub category: Option<String>,
    pub description: Option<String>,
    pub country: Option<String>,
    pub language: Option<String>,
    pub status: Option<WebsiteStatus>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StartVerificationRequest {
    pub method: VerificationMethod,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreatePlacementRequest {
    pub name: String,
    pub placement_type: Option<String>,
    pub format: String,
    pub width: Option<i32>,
    pub height: Option<i32>,
    #[serde(default = "default_true")]
    pub responsive: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdatePlacementRequest {
    pub name: Option<String>,
    pub placement_type: Option<String>,
    pub format: Option<String>,
    pub width: Option<Option<i32>>,
    pub height: Option<Option<i32>>,
    pub responsive: Option<bool>,
    pub status: Option<PlacementStatus>,
}

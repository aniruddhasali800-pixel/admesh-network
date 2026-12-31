use crate::utils::http_client::{resolve_and_validate_url, validate_public_url_syntax};
use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use reqwest::redirect::Policy;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use url::Url;
use uuid::Uuid;

const MAX_SCAN_REDIRECTS: usize = 3;
const MAX_SCAN_BYTES: usize = 256 * 1024;
const SCAN_TIMEOUT: Duration = Duration::from_secs(6);

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanStatus {
    Completed,
    Failed,
}

impl ScanStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Failed => "failed",
        }
    }

    pub fn from_db_str(raw: &str) -> Self {
        match raw {
            "completed" => Self::Completed,
            _ => Self::Failed,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ScanFinding {
    pub severity: String,
    pub code: String,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WebsiteScanRecord {
    pub id: Uuid,
    pub organization_id: Uuid,
    pub website_id: Uuid,
    pub target_url: String,
    pub status: ScanStatus,
    pub http_status: Option<i32>,
    pub content_type: Option<String>,
    pub page_title: Option<String>,
    pub meta_description: Option<String>,
    pub language: Option<String>,
    pub has_https: bool,
    pub has_csp_header: bool,
    pub detected_sdk: bool,
    pub detected_placement_ids: Vec<String>,
    pub detected_categories: Vec<String>,
    pub findings: Vec<ScanFinding>,
    pub error_message: Option<String>,
    pub scanned_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug)]
pub struct FetchedPage {
    pub final_url: String,
    pub status_code: u16,
    pub content_type: Option<String>,
    pub has_csp_header: bool,
    pub body: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ExtractedHtmlMetadata {
    pub page_title: Option<String>,
    pub meta_description: Option<String>,
    pub language: Option<String>,
    pub detected_sdk: bool,
    pub detected_placement_ids: Vec<String>,
    pub detected_categories: Vec<String>,
}

#[async_trait]
pub trait HtmlPageFetcher: Send + Sync {
    async fn fetch_page(&self, url: &Url) -> Result<FetchedPage>;
}

pub struct SafeHtmlPageFetcher;

#[async_trait]
impl HtmlPageFetcher for SafeHtmlPageFetcher {
    async fn fetch_page(&self, initial_url: &Url) -> Result<FetchedPage> {
        let mut current_url = initial_url.clone();

        for hop in 0..=MAX_SCAN_REDIRECTS {
            let pinned_addr = resolve_and_validate_url(&current_url).await?;
            let host = current_url
                .host_str()
                .context("URL missing host")?
                .to_string();

            let client = reqwest::Client::builder()
                .redirect(Policy::none())
                .timeout(SCAN_TIMEOUT)
                .resolve(&host, pinned_addr)
                .user_agent("NorthstarWebsiteScanner/1.0")
                .build()
                .context("build SSRF-protected scanner HTTP client")?;

            let response = client
                .get(current_url.clone())
                .header(reqwest::header::ACCEPT, "text/html,application/xhtml+xml")
                .send()
                .await
                .with_context(|| format!("website scan request failed for {current_url}"))?;

            if response.status().is_redirection() {
                if hop == MAX_SCAN_REDIRECTS {
                    bail!("too many HTTP redirects during website scan");
                }
                let location = response
                    .headers()
                    .get(reqwest::header::LOCATION)
                    .and_then(|v| v.to_str().ok())
                    .context("redirect response missing Location header")?;
                let next_url = current_url
                    .join(location)
                    .context("invalid redirect target URL")?;
                validate_public_url_syntax(&next_url)?;
                current_url = next_url;
                continue;
            }

            let status_code = response.status().as_u16();
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string());
            let has_csp_header = response
                .headers()
                .contains_key(reqwest::header::CONTENT_SECURITY_POLICY);

            let bytes = response
                .bytes()
                .await
                .context("read website scan response body")?;
            let slice = if bytes.len() > MAX_SCAN_BYTES {
                &bytes[..MAX_SCAN_BYTES]
            } else {
                &bytes[..]
            };
            let body = String::from_utf8_lossy(slice).into_owned();

            return Ok(FetchedPage {
                final_url: current_url.to_string(),
                status_code,
                content_type,
                has_csp_header,
                body,
            });
        }

        bail!("redirect limit exceeded")
    }
}

/// Pure-Rust HTML metadata and Northstar integration extractor.
/// Operates on static HTML without executing JavaScript.
pub fn extract_html_metadata(html: &str, public_site_id: &str) -> ExtractedHtmlMetadata {
    let lower = html.to_ascii_lowercase();

    let page_title = extract_between_tags(html, &lower, "<title", "</title>")
        .map(collapse_whitespace)
        .filter(|s| !s.is_empty());

    let meta_description = extract_meta_content(html, &lower, "description")
        .map(collapse_whitespace)
        .filter(|s| !s.is_empty());

    let language = extract_html_lang(html, &lower);

    let detected_sdk = lower.contains(&public_site_id.to_ascii_lowercase())
        || lower.contains("/sdk.js")
        || lower.contains("northstar-ad-network")
        || lower.contains("data-northstar-site-id");

    let detected_placement_ids = extract_attr_values(html, &lower, "data-placement-id");
    let detected_categories =
        infer_categories(&lower, page_title.as_deref(), meta_description.as_deref());

    ExtractedHtmlMetadata {
        page_title,
        meta_description,
        language,
        detected_sdk,
        detected_placement_ids,
        detected_categories,
    }
}

pub fn evaluate_scan_findings(
    has_https: bool,
    status_code: u16,
    meta: &ExtractedHtmlMetadata,
    expected_placement_count: usize,
) -> Vec<ScanFinding> {
    let mut findings = Vec::new();

    if !has_https {
        findings.push(ScanFinding {
            severity: "warning".to_string(),
            code: "missing_https".to_string(),
            message:
                "Site did not respond over HTTPS; HTTPS is recommended for publisher integrations."
                    .to_string(),
        });
    }
    if !(200..300).contains(&status_code) {
        findings.push(ScanFinding {
            severity: "error".to_string(),
            code: "non_2xx_status".to_string(),
            message: format!("Homepage returned HTTP status {status_code}."),
        });
    }
    if meta.page_title.is_none() {
        findings.push(ScanFinding {
            severity: "info".to_string(),
            code: "missing_title".to_string(),
            message: "No <title> tag was found on the scanned page.".to_string(),
        });
    }
    if !meta.detected_sdk {
        findings.push(ScanFinding {
            severity: "warning".to_string(),
            code: "sdk_not_detected".to_string(),
            message: "Publisher SDK snippet was not detected in the static HTML response."
                .to_string(),
        });
    }
    if expected_placement_count > 0 && meta.detected_placement_ids.is_empty() {
        findings.push(ScanFinding {
            severity: "info".to_string(),
            code: "placements_not_detected".to_string(),
            message: "Enabled placements exist, but no data-placement-id mount elements were detected in static HTML.".to_string(),
        });
    }

    findings
}

fn extract_between_tags(
    html: &str,
    lower: &str,
    open_prefix: &str,
    close_tag: &str,
) -> Option<String> {
    let start_open = lower.find(open_prefix)?;
    let after_gt = lower[start_open..].find('>')? + start_open + 1;
    let end = lower[after_gt..].find(close_tag)? + after_gt;
    Some(html[after_gt..end].to_string())
}

fn extract_meta_content(html: &str, lower: &str, name_value: &str) -> Option<String> {
    let mut cursor = 0;
    while let Some(rel) = lower[cursor..].find("<meta") {
        let start = cursor + rel;
        let end = match lower[start..].find('>') {
            Some(off) => start + off + 1,
            None => break,
        };
        let tag_raw = &html[start..end];
        let tag_lower = &lower[start..end];
        let target_a = format!("name=\"{name_value}\"");
        let target_b = format!("name='{name_value}'");
        if tag_lower.contains(&target_a) || tag_lower.contains(&target_b) {
            return extract_single_attr(tag_raw, tag_lower, "content");
        }
        cursor = end;
    }
    None
}

fn extract_html_lang(html: &str, lower: &str) -> Option<String> {
    let start = lower.find("<html")?;
    let end = lower[start..].find('>')? + start + 1;
    extract_single_attr(&html[start..end], &lower[start..end], "lang")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s.len() <= 32)
}

fn extract_attr_values(html: &str, lower: &str, attr_name: &str) -> Vec<String> {
    let needle = format!("{attr_name}=");
    let mut values = Vec::new();
    let mut cursor = 0;
    while let Some(rel) = lower[cursor..].find(&needle) {
        let val_start = cursor + rel + needle.len();
        if let Some(val) = parse_attr_value(&html[val_start..]) {
            let trimmed = val.trim().to_string();
            if !trimmed.is_empty() && !values.contains(&trimmed) {
                values.push(trimmed);
            }
            if values.len() >= 50 {
                break;
            }
        }
        cursor = val_start;
    }
    values
}

fn extract_single_attr(tag_raw: &str, tag_lower: &str, attr_name: &str) -> Option<String> {
    let needle = format!("{attr_name}=");
    let rel = tag_lower.find(&needle)?;
    parse_attr_value(&tag_raw[rel + needle.len()..])
}

fn parse_attr_value(rest: &str) -> Option<String> {
    let trimmed = rest.trim_start();
    let first = trimmed.chars().next()?;
    if first == '"' || first == '\'' {
        let inner = &trimmed[first.len_utf8()..];
        let end = inner.find(first)?;
        Some(inner[..end].to_string())
    } else {
        let end = trimmed
            .find(|c: char| c.is_whitespace() || c == '>')
            .unwrap_or(trimmed.len());
        Some(trimmed[..end].to_string())
    }
}

fn collapse_whitespace(input: String) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn infer_categories(
    lower_html: &str,
    title: Option<&str>,
    description: Option<&str>,
) -> Vec<String> {
    let corpus = format!(
        "{} {} {}",
        title.unwrap_or_default().to_ascii_lowercase(),
        description.unwrap_or_default().to_ascii_lowercase(),
        &lower_html[..lower_html.len().min(4096)]
    );

    let rules: &[(&str, &[&str])] = &[
        (
            "technology",
            &[
                "software",
                "developer",
                "rust",
                "javascript",
                "cloud",
                "api",
            ],
        ),
        (
            "news",
            &["breaking", "headline", "journalism", "news", "editorial"],
        ),
        (
            "finance",
            &["finance", "investing", "markets", "banking", "stocks"],
        ),
        (
            "gaming",
            &["game", "gaming", "esports", "player", "multiplayer"],
        ),
        (
            "education",
            &["tutorial", "course", "learn", "guide", "documentation"],
        ),
        (
            "commerce",
            &["shop", "store", "pricing", "checkout", "product"],
        ),
    ];

    let mut matched = Vec::new();
    for (category, keywords) in rules {
        if keywords.iter().any(|kw| corpus.contains(kw)) {
            matched.push((*category).to_string());
        }
    }
    matched
}

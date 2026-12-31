use crate::modules::{
    placements::{PlacementRecord, PlacementStatus},
    website_scanner::WebsiteScanRecord,
    websites::{IntegrationStatus, WebsiteRecord, WebsiteStatus},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlacementSnippet {
    pub placement_id: Uuid,
    pub name: String,
    pub placement_type: String,
    pub format: String,
    pub html: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IntegrationBundle {
    pub publisher_id: Uuid,
    pub website_id: Uuid,
    pub public_site_id: String,
    pub domain: String,
    pub integration_status: IntegrationStatus,
    pub config_version: i32,
    pub config_url: String,
    pub sdk_script_url: String,
    pub html_snippet: String,
    pub react_snippet: String,
    pub rest_api_example: String,
    pub placement_snippets: Vec<PlacementSnippet>,
    pub ad_delivery_enabled: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DiagnosticCheck {
    pub key: String,
    pub label: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IntegrationDiagnostics {
    pub website_id: Uuid,
    pub public_site_id: String,
    pub domain: String,
    pub overall_status: String,
    pub integration_status: IntegrationStatus,
    pub domain_verified: bool,
    pub enabled_placements_count: usize,
    pub sdk_detected: bool,
    pub config_version: i32,
    pub ad_delivery_enabled: bool,
    pub latest_scan: Option<WebsiteScanRecord>,
    pub checks: Vec<DiagnosticCheck>,
}

pub fn build_integration_bundle(
    website: &WebsiteRecord,
    placements: &[PlacementRecord],
    base_url: &str,
) -> IntegrationBundle {
    let base = base_url.trim_end_matches('/');
    let config_url = format!(
        "{base}/api/v1/public/integrations/{}/config",
        website.public_site_id
    );
    let sdk_script_url = format!(
        "{base}/api/v1/public/integrations/{}/sdk.js",
        website.public_site_id
    );

    let html_snippet = format!(
        "<script async src=\"{sdk_script_url}\" data-northstar-site-id=\"{}\"></script>",
        website.public_site_id
    );

    let react_snippet = format!(
        "useEffect(() => {{\n  const script = document.createElement('script');\n  script.async = true;\n  script.src = '{sdk_script_url}';\n  script.dataset.northstarSiteId = '{}';\n  document.head.appendChild(script);\n  return () => {{ script.remove(); }};\n}}, []);",
        website.public_site_id
    );

    let rest_api_example = format!("curl -s \"{config_url}\"");

    let placement_snippets = placements
        .iter()
        .filter(|p| p.status == PlacementStatus::Enabled)
        .map(|p| PlacementSnippet {
            placement_id: p.id,
            name: p.name.clone(),
            placement_type: p.placement_type.as_str().to_string(),
            format: p.format.as_str().to_string(),
            html: format!(
                "<div data-northstar-site-id=\"{}\" data-placement-id=\"{}\" data-format=\"{}\"></div>",
                website.public_site_id,
                p.id,
                p.format.as_str()
            ),
        })
        .collect();

    IntegrationBundle {
        publisher_id: website.publisher_id,
        website_id: website.id,
        public_site_id: website.public_site_id.clone(),
        domain: website.domain.clone(),
        integration_status: website.integration_status,
        config_version: website.config_version,
        config_url,
        sdk_script_url,
        html_snippet,
        react_snippet,
        rest_api_example,
        placement_snippets,
        ad_delivery_enabled: false,
    }
}

pub fn build_integration_diagnostics(
    website: &WebsiteRecord,
    placements: &[PlacementRecord],
    latest_scan: Option<WebsiteScanRecord>,
) -> IntegrationDiagnostics {
    let domain_verified = website.status == WebsiteStatus::Verified;
    let enabled_placements_count = placements
        .iter()
        .filter(|p| p.status == PlacementStatus::Enabled)
        .count();
    let sdk_detected = latest_scan.as_ref().is_some_and(|s| s.detected_sdk);

    let checks = vec![
        DiagnosticCheck {
            key: "domain_verification".to_string(),
            label: "Domain ownership verified".to_string(),
            passed: domain_verified,
            detail: if domain_verified {
                format!("Domain '{}' is verified.", website.domain)
            } else {
                format!(
                    "Domain '{}' is currently '{}'. Complete DNS TXT or HTTP verification.",
                    website.domain,
                    website.status.as_str()
                )
            },
        },
        DiagnosticCheck {
            key: "placements_configured".to_string(),
            label: "Active placements configured".to_string(),
            passed: enabled_placements_count > 0,
            detail: if enabled_placements_count > 0 {
                format!("{enabled_placements_count} enabled placement(s) configured.")
            } else {
                "No enabled placements configured yet.".to_string()
            },
        },
        DiagnosticCheck {
            key: "website_scanned".to_string(),
            label: "Website scan completed".to_string(),
            passed: latest_scan.is_some(),
            detail: if let Some(ref scan) = latest_scan {
                format!(
                    "Last scan status: '{}' at {}.",
                    scan.status.as_str(),
                    scan.scanned_at
                )
            } else {
                "No website scan has been run yet.".to_string()
            },
        },
        DiagnosticCheck {
            key: "sdk_detected".to_string(),
            label: "SDK snippet detected".to_string(),
            passed: sdk_detected,
            detail: if sdk_detected {
                "SDK loader marker was detected in the latest scan.".to_string()
            } else {
                "SDK loader was not detected in static HTML yet.".to_string()
            },
        },
    ];

    let overall_status = if domain_verified && enabled_placements_count > 0 && sdk_detected {
        "ready"
    } else if domain_verified && enabled_placements_count > 0 {
        "awaiting_sdk"
    } else if domain_verified {
        "needs_placements"
    } else {
        "pending_verification"
    };

    IntegrationDiagnostics {
        website_id: website.id,
        public_site_id: website.public_site_id.clone(),
        domain: website.domain.clone(),
        overall_status: overall_status.to_string(),
        integration_status: website.integration_status,
        domain_verified,
        enabled_placements_count,
        sdk_detected,
        config_version: website.config_version,
        ad_delivery_enabled: false,
        latest_scan,
        checks,
    }
}

/// Generates a lightweight, read-only browser loader script for a public website ID.
/// Does not contain secrets or claim live ad delivery is active.
pub fn render_sdk_loader_js(public_site_id: &str, config_url: &str) -> String {
    format!(
        "/* Northstar Publisher Integration Loader (read-only config bootstrap; live ad delivery disabled) */\n\
(function () {{\n\
  var siteId = {site_id:?};\n\
  var configUrl = {config_url:?};\n\
  window.NorthstarAdNetwork = window.NorthstarAdNetwork || {{\n\
    siteId: siteId,\n\
    configUrl: configUrl,\n\
    adDeliveryEnabled: false,\n\
    config: null\n\
  }};\n\
  fetch(configUrl, {{ credentials: 'omit' }})\n\
    .then(function (res) {{ return res.ok ? res.json() : null; }})\n\
    .then(function (payload) {{\n\
      if (!payload || !payload.data) return;\n\
      window.NorthstarAdNetwork.config = payload.data;\n\
      window.NorthstarAdNetwork.adDeliveryEnabled = Boolean(payload.data.ad_delivery_enabled);\n\
      var slots = document.querySelectorAll('[data-placement-id]');\n\
      for (var i = 0; i < slots.length; i++) {{\n\
        slots[i].setAttribute('data-northstar-initialized', 'true');\n\
      }}\n\
    }})\n\
    .catch(function () {{ /* silent bootstrap failure */ }});\n\
}})();\n",
        site_id = public_site_id,
        config_url = config_url
    )
}

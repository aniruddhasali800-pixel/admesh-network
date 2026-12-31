use ad_network_backend::{
    api::extractors::DefaultPublisherAuthorizer,
    app,
    infrastructure::postgres::migrator,
    modules::{
        domains::{
            DnsTxtLookup, DomainVerificationStatus, HttpChallengeFetcher,
            normalize_and_validate_domain,
        },
        publishers::{
            repository::{InMemoryPublisherRepository, PublisherRepository},
            service::PublisherService,
        },
        website_scanner::{FetchedPage, HtmlPageFetcher, extract_html_metadata},
    },
    state::AppState,
    utils::http_client::{is_forbidden_ip, resolve_and_validate_url, validate_public_url_syntax},
};
use anyhow::Result;
use async_trait::async_trait;
use axum::{
    body::Body,
    http::{Method, Request, StatusCode},
};
use chrono::{Duration, Utc};
use serde_json::{Value, json};
use std::{collections::HashMap, net::IpAddr, sync::Arc};
use tokio::sync::RwLock;
use tower::ServiceExt;
use url::Url;
use uuid::Uuid;

#[derive(Default)]
struct MockVerifiers {
    txt_records: RwLock<HashMap<String, Vec<String>>>,
    http_files: RwLock<HashMap<String, String>>,
    scanned_pages: RwLock<HashMap<String, FetchedPage>>,
}

#[async_trait]
impl HtmlPageFetcher for MockVerifiers {
    async fn fetch_page(&self, url: &Url) -> Result<FetchedPage> {
        self.scanned_pages
            .read()
            .await
            .get(url.as_str())
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("scan target unreachable"))
    }
}

#[async_trait]
impl DnsTxtLookup for MockVerifiers {
    async fn lookup_txt(&self, hostname: &str) -> Result<Vec<String>> {
        Ok(self
            .txt_records
            .read()
            .await
            .get(hostname)
            .cloned()
            .unwrap_or_default())
    }
}

#[async_trait]
impl HttpChallengeFetcher for MockVerifiers {
    async fn fetch_verification_file(&self, url: &Url) -> Result<String> {
        self.http_files
            .read()
            .await
            .get(url.as_str())
            .cloned()
            .ok_or_else(|| anyhow::anyhow!("404 not found"))
    }
}

fn dev_authorizer() -> Arc<DefaultPublisherAuthorizer> {
    Arc::new(DefaultPublisherAuthorizer {
        allow_dev_auth: true,
        is_production: false,
        jwt_hs256_secret: None,
        expected_issuer: None,
    })
}

fn prod_authorizer() -> Arc<DefaultPublisherAuthorizer> {
    Arc::new(DefaultPublisherAuthorizer {
        allow_dev_auth: false,
        is_production: true,
        jwt_hs256_secret: Some("test-secret-key-for-hs256".to_string()),
        expected_issuer: None,
    })
}

async fn setup_test_app() -> (
    axum::Router,
    Arc<InMemoryPublisherRepository>,
    Arc<MockVerifiers>,
) {
    let repo = Arc::new(InMemoryPublisherRepository::new());
    let verifiers = Arc::new(MockVerifiers::default());
    let service = PublisherService::with_verifiers_and_scanner(
        repo.clone(),
        verifiers.clone(),
        verifiers.clone(),
        verifiers.clone(),
    );
    let state = AppState::for_testing(service, dev_authorizer());
    let app = app::build_app(state).await;
    (app, repo, verifiers)
}

async fn send_json(
    app: &axum::Router,
    method: Method,
    uri: &str,
    org_id: Option<Uuid>,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(org) = org_id {
        builder = builder.header("x-dev-org-id", org.to_string());
    }
    let req = if let Some(payload) = body {
        builder
            .header("content-type", "application/json")
            .body(Body::from(payload.to_string()))
            .unwrap()
    } else {
        builder.body(Body::empty()).unwrap()
    };

    let resp = app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let parsed: Value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes)
            .unwrap_or(Value::String(String::from_utf8_lossy(&bytes).to_string()))
    };
    (status, parsed)
}

#[tokio::test]
async fn website_registration_normalization_duplicates_and_invalid_urls() {
    let (app, _, _) = setup_test_app().await;
    let org_a = Uuid::new_v4();
    let org_b = Uuid::new_v4();

    // Valid registration normalizes canonical URL & hostname
    let (st, created) = send_json(
        &app,
        Method::POST,
        "/api/v1/publishers/websites",
        Some(org_a),
        Some(json!({
            "name": "Northstar Blog",
            "domain": "HTTPS://Blog.Example.COM/articles?x=1",
            "category": "technology",
            "description": "Engineering articles",
            "country": "US",
            "language": "en"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(created["data"]["domain"], "blog.example.com");
    assert_eq!(created["data"]["canonical_url"], "https://blog.example.com");
    assert_eq!(created["data"]["status"], "pending_verification");

    // Duplicate domain across same or another publisher returns 409 Conflict
    let (st_dup, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/publishers/websites",
        Some(org_b),
        Some(json!({
            "name": "Duplicate Site",
            "domain": "blog.example.com",
            "category": "technology",
            "language": "en"
        })),
    )
    .await;
    assert_eq!(st_dup, StatusCode::CONFLICT);

    // Invalid URLs rejected with 400
    for bad_domain in [
        "",
        "not-a-domain",
        "ftp://example.com",
        "http://localhost",
        "http://127.0.0.1",
        "https://user:pass@example.com",
        "https://169.254.169.254",
    ] {
        let (st_bad, _) = send_json(
            &app,
            Method::POST,
            "/api/v1/publishers/websites",
            Some(org_a),
            Some(json!({
                "name": "Bad Site",
                "domain": bad_domain,
                "category": "technology",
                "language": "en"
            })),
        )
        .await;
        assert_eq!(
            st_bad,
            StatusCode::BAD_REQUEST,
            "expected invalid domain '{bad_domain}' to return 400"
        );
    }
}

#[tokio::test]
async fn dns_and_http_domain_verification_and_expired_challenges() {
    let (app, repo, verifiers) = setup_test_app().await;
    let org = Uuid::new_v4();

    // Register two websites
    let (_, site_dns) = send_json(
        &app,
        Method::POST,
        "/api/v1/publishers/websites",
        Some(org),
        Some(json!({
            "name": "DNS Site",
            "domain": "dns-verify.example.org",
            "category": "technology",
            "language": "en"
        })),
    )
    .await;
    let dns_site_id = Uuid::parse_str(site_dns["data"]["id"].as_str().unwrap()).unwrap();

    // Start DNS verification
    let (st_start, start_body) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{dns_site_id}/verify"),
        Some(org),
        Some(json!({ "method": "dns_txt" })),
    )
    .await;
    assert_eq!(st_start, StatusCode::OK);
    let host = start_body["data"]["instructions"]["dns_host"]
        .as_str()
        .unwrap()
        .to_string();
    let token = start_body["data"]["instructions"]["dns_value"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(host, "_adnetwork-verification.dns-verify.example.org");
    assert!(token.starts_with("adnetwork-verification="));

    // Check fails before DNS TXT record is published
    let (st_fail, fail_body) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{dns_site_id}/verification/check"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_fail, StatusCode::OK);
    assert_eq!(fail_body["data"]["verified"], false);
    assert_eq!(fail_body["data"]["challenge"]["status"], "failed");

    // Publish DNS TXT record and retry verification
    verifiers
        .txt_records
        .write()
        .await
        .insert(host, vec![token]);

    let (st_ok, ok_body) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{dns_site_id}/verification/check"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_ok, StatusCode::OK);
    assert_eq!(ok_body["data"]["verified"], true);
    assert_eq!(ok_body["data"]["website_status"], "verified");

    // History records both attempts
    let (st_hist, hist_body) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/publishers/websites/{dns_site_id}/verification"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_hist, StatusCode::OK);
    assert_eq!(hist_body["data"]["history"].as_array().unwrap().len(), 2);

    // Audit records persisted for verification lifecycle
    let audits = repo.list_audit_logs(org).await.unwrap();
    assert!(
        audits
            .iter()
            .any(|a| a.action == "domain_verification_started")
    );
    assert!(
        audits
            .iter()
            .any(|a| a.action == "domain_verification_failed")
    );
    assert!(
        audits
            .iter()
            .any(|a| a.action == "domain_verification_succeeded")
    );

    // Second site: HTTP verification + expired challenge handling
    let (_, site_http) = send_json(
        &app,
        Method::POST,
        "/api/v1/publishers/websites",
        Some(org),
        Some(json!({
            "name": "HTTP Site",
            "domain": "http-verify.example.org",
            "category": "news",
            "language": "en"
        })),
    )
    .await;
    let http_site_id = Uuid::parse_str(site_http["data"]["id"].as_str().unwrap()).unwrap();

    let (_, http_start) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{http_site_id}/verify"),
        Some(org),
        Some(json!({ "method": "http_file" })),
    )
    .await;
    let file_url = http_start["data"]["instructions"]["http_file_url"]
        .as_str()
        .unwrap()
        .to_string();
    let http_token = http_start["data"]["instructions"]["http_file_content"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        file_url,
        "https://http-verify.example.org/.well-known/adnetwork-verification.txt"
    );
    assert!(http_token.starts_with("adnetwork-verification="));

    // Force challenge expiry in repository and verify 410 Gone
    let mut ch = repo
        .get_domain_challenge(http_site_id)
        .await
        .unwrap()
        .unwrap();
    ch.expires_at = Some(Utc::now() - Duration::minutes(5));
    repo.upsert_domain_challenge(ch).await.unwrap();

    let (st_exp, exp_body) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{http_site_id}/verification/check"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_exp, StatusCode::GONE);
    assert_eq!(exp_body["error"]["code"], "challenge_expired");

    // Re-issue challenge, publish HTTP file, and verify
    let (_, retry_start) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{http_site_id}/verify"),
        Some(org),
        Some(json!({ "method": "http_file" })),
    )
    .await;
    let retry_token = retry_start["data"]["instructions"]["http_file_content"]
        .as_str()
        .unwrap()
        .to_string();
    assert_ne!(retry_token, http_token);

    verifiers
        .http_files
        .write()
        .await
        .insert(file_url, retry_token);

    let (st_http_ok, http_ok_body) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{http_site_id}/verification/check"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_http_ok, StatusCode::OK);
    assert_eq!(http_ok_body["data"]["verified"], true);
    assert_eq!(
        http_ok_body["data"]["challenge"]["status"],
        DomainVerificationStatus::Verified.as_str()
    );
}

#[tokio::test]
async fn publisher_isolation_and_fail_closed_auth_and_api_validation() {
    let (app, _, _) = setup_test_app().await;
    let org_a = Uuid::new_v4();
    let org_b = Uuid::new_v4();

    // Unauthenticated requests are rejected with 401
    let (st_unauth, _) = send_json(&app, Method::GET, "/api/v1/publishers/me", None, None).await;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);

    // Production authorizer rejects x-dev-org-id header with 401
    let prod_repo = Arc::new(InMemoryPublisherRepository::new());
    let prod_service = PublisherService::new(prod_repo);
    let prod_app = app::build_app(AppState::for_testing(prod_service, prod_authorizer())).await;
    let (st_prod_dev_hdr, _) = send_json(
        &prod_app,
        Method::GET,
        "/api/v1/publishers/me",
        Some(org_a),
        None,
    )
    .await;
    assert_eq!(st_prod_dev_hdr, StatusCode::UNAUTHORIZED);

    // Publisher A registers a website
    let (_, site_res) = send_json(
        &app,
        Method::POST,
        "/api/v1/publishers/websites",
        Some(org_a),
        Some(json!({
            "name": "Owner A Site",
            "domain": "ownera.example.com",
            "category": "technology",
            "language": "en"
        })),
    )
    .await;
    let site_id = site_res["data"]["id"].as_str().unwrap();

    // Publisher B cannot read, update, verify, configure, or delete Publisher A's website
    for (method, path) in [
        (
            Method::GET,
            format!("/api/v1/publishers/websites/{site_id}"),
        ),
        (
            Method::GET,
            format!("/api/v1/publishers/websites/{site_id}/config"),
        ),
        (
            Method::GET,
            format!("/api/v1/publishers/websites/{site_id}/verification"),
        ),
        (
            Method::DELETE,
            format!("/api/v1/publishers/websites/{site_id}"),
        ),
    ] {
        let (st, _) = send_json(&app, method, &path, Some(org_b), None).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
    }

    // Client cannot spoof verified status via PATCH
    let (st_spoof, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/v1/publishers/websites/{site_id}"),
        Some(org_a),
        Some(json!({ "status": "verified" })),
    )
    .await;
    assert_eq!(st_spoof, StatusCode::BAD_REQUEST);

    // Unknown fields (like client-supplied publisher_id) are rejected
    let (st_unknown, _) = send_json(
        &app,
        Method::POST,
        "/api/v1/publishers/websites",
        Some(org_a),
        Some(json!({
            "publisher_id": Uuid::new_v4(),
            "name": "Spoof",
            "domain": "spoof.example.com",
            "category": "tech",
            "language": "en"
        })),
    )
    .await;
    assert_eq!(st_unknown, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn placement_lifecycle_validation_and_config_generation() {
    let (app, _, verifiers) = setup_test_app().await;
    let org = Uuid::new_v4();

    // Profile & settings update
    let (st_prof, prof_body) = send_json(
        &app,
        Method::PATCH,
        "/api/v1/publishers/profile",
        Some(org),
        Some(json!({
            "display_name": "Northstar Media",
            "country": "US",
            "settings": {
                "default_currency": "USD",
                "auto_verify_retry": true,
                "email_notifications": true
            }
        })),
    )
    .await;
    assert_eq!(st_prof, StatusCode::OK);
    let publisher_id = prof_body["data"]["id"].as_str().unwrap().to_string();
    assert_eq!(prof_body["data"]["display_name"], "Northstar Media");

    // Register & verify website
    let (_, site_res) = send_json(
        &app,
        Method::POST,
        "/api/v1/publishers/websites",
        Some(org),
        Some(json!({
            "name": "Config Site",
            "domain": "config.example.net",
            "category": "technology",
            "language": "en"
        })),
    )
    .await;
    let site_id = site_res["data"]["id"].as_str().unwrap().to_string();
    let public_site_id = site_res["data"]["public_site_id"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(public_site_id.starts_with("site_"));

    let (_, start_res) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{site_id}/verify"),
        Some(org),
        Some(json!({ "method": "dns_txt" })),
    )
    .await;
    let host = start_res["data"]["instructions"]["dns_host"]
        .as_str()
        .unwrap()
        .to_string();
    let token = start_res["data"]["instructions"]["dns_value"]
        .as_str()
        .unwrap()
        .to_string();
    verifiers
        .txt_records
        .write()
        .await
        .insert(host, vec![token]);
    send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{site_id}/verification/check"),
        Some(org),
        None,
    )
    .await;

    // Invalid placement format & dimensions rejected
    let (st_bad_fmt, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{site_id}/placements"),
        Some(org),
        Some(json!({ "name": "Bad", "format": "popup_spam", "width": 300, "height": 250, "responsive": false })),
    )
    .await;
    assert_eq!(st_bad_fmt, StatusCode::BAD_REQUEST);

    let (st_bad_dim, _) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{site_id}/placements"),
        Some(org),
        Some(json!({ "name": "Tiny", "format": "banner", "width": 10, "height": 10, "responsive": false })),
    )
    .await;
    assert_eq!(st_bad_dim, StatusCode::BAD_REQUEST);

    // Create placement with placement_type and image format
    let (st_plc, plc_res) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{site_id}/placements"),
        Some(org),
        Some(json!({
            "name": "Header Leaderboard",
            "placement_type": "article_top",
            "format": "image",
            "width": 728,
            "height": 90,
            "responsive": true
        })),
    )
    .await;
    assert_eq!(st_plc, StatusCode::CREATED);
    assert_eq!(plc_res["data"]["placement_type"], "article_top");
    assert_eq!(plc_res["data"]["format"], "image");
    let plc_id = plc_res["data"]["id"].as_str().unwrap().to_string();

    // Config reflects real DB records and sets ad_delivery_enabled=false
    let (st_cfg, cfg_res) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/publishers/websites/{site_id}/config"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_cfg, StatusCode::OK);
    assert_eq!(cfg_res["data"]["schema_version"], "1.0");
    assert_eq!(cfg_res["data"]["publisher_id"], publisher_id);
    assert_eq!(cfg_res["data"]["website_id"], site_id);
    assert_eq!(cfg_res["data"]["public_site_id"], public_site_id);
    assert_eq!(cfg_res["data"]["domain"], "config.example.net");
    assert_eq!(cfg_res["data"]["integration"]["enabled"], true);
    assert_eq!(cfg_res["data"]["integration"]["type"], "javascript");
    assert_eq!(cfg_res["data"]["features"]["website_ads"], true);
    assert_eq!(
        cfg_res["data"]["integration_status"],
        "ready_for_sdk_integration"
    );
    assert_eq!(cfg_res["data"]["ad_delivery_enabled"], false);
    assert_eq!(cfg_res["data"]["placements"].as_array().unwrap().len(), 1);
    assert_eq!(
        cfg_res["data"]["placements"][0]["placement_type"],
        "article_top"
    );
    assert!(
        cfg_res["data"]["supported_formats"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "image")
    );

    // Public read-only config endpoint works WITHOUT authentication and exposes no secrets
    let (st_pub_cfg, pub_cfg_res) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/public/integrations/{public_site_id}/config"),
        None,
        None,
    )
    .await;
    assert_eq!(st_pub_cfg, StatusCode::OK);
    assert_eq!(pub_cfg_res["data"]["schema_version"], "1.0");
    assert_eq!(pub_cfg_res["data"]["public_site_id"], public_site_id);
    assert!(pub_cfg_res["data"].get("challenge_hash").is_none());
    assert!(pub_cfg_res["data"].get("secret").is_none());

    // Refresh config endpoint bumps config_version
    let (st_ref, ref_res) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{site_id}/config/refresh"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_ref, StatusCode::OK);
    assert!(
        ref_res["data"]["config_version"].as_i64().unwrap()
            > cfg_res["data"]["config_version"].as_i64().unwrap()
    );

    // Disable placement -> excluded from active config placements & config_version bumps
    let (st_upd, upd_res) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/v1/publishers/placements/{plc_id}"),
        Some(org),
        Some(json!({ "status": "disabled", "name": "Header Leaderboard v2" })),
    )
    .await;
    assert_eq!(st_upd, StatusCode::OK);
    assert_eq!(upd_res["data"]["status"], "disabled");

    let (_, cfg_after_disable) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/publishers/websites/{site_id}/config"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(
        cfg_after_disable["data"]["placements"]
            .as_array()
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        cfg_after_disable["data"]["integration_status"],
        "not_configured"
    );
    assert!(
        cfg_after_disable["data"]["config_version"]
            .as_i64()
            .unwrap()
            > cfg_res["data"]["config_version"].as_i64().unwrap()
    );

    // Delete placement
    let (st_del, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/v1/publishers/placements/{plc_id}"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_del, StatusCode::OK);
}

#[tokio::test]
async fn ssrf_protection_blocks_private_loopback_and_metadata_targets() {
    for ip_str in [
        "127.0.0.1",
        "10.1.2.3",
        "172.16.0.5",
        "192.168.0.1",
        "169.254.169.254",
        "::1",
        "fe80::1",
        "fc00::1",
    ] {
        let ip: IpAddr = ip_str.parse().unwrap();
        assert!(is_forbidden_ip(ip), "expected {ip_str} to be forbidden");
    }

    for url_str in [
        "http://localhost/.well-known/northstar-verification.txt",
        "https://127.0.0.1/.well-known/northstar-verification.txt",
        "http://169.254.169.254/latest/meta-data",
        "file:///etc/passwd",
        "https://metadata.internal/token",
    ] {
        let u = Url::parse(url_str).unwrap();
        assert!(validate_public_url_syntax(&u).is_err());
        assert!(resolve_and_validate_url(&u).await.is_err());
    }

    assert!(normalize_and_validate_domain("http://localhost:8080").is_err());
    assert!(normalize_and_validate_domain("192.168.1.1").is_err());
    assert_eq!(
        normalize_and_validate_domain("https://Publisher.Site.com/").unwrap(),
        (
            "publisher.site.com".to_string(),
            "https://publisher.site.com".to_string()
        )
    );
}

#[test]
fn database_migrations_include_publisher_portal_schema() {
    let m = migrator();
    let versions: Vec<i64> = m.iter().map(|mig| mig.version).collect();
    assert!(versions.contains(&1), "expected initial 0001 migration");
    assert!(
        versions.contains(&26),
        "expected 0026_publisher_portal migration"
    );
    assert!(
        versions.contains(&27),
        "expected 0027_publisher_config_and_types migration"
    );
    assert!(
        versions.contains(&28),
        "expected 0028_website_scans migration"
    );

    let m26 = m.iter().find(|mig| mig.version == 26).unwrap();
    let sql = m26.sql.as_ref();
    assert!(sql.contains("ALTER TABLE publishers"));
    assert!(sql.contains("ALTER TABLE websites"));
    assert!(sql.contains("ALTER TABLE domains"));
    assert!(sql.contains("CREATE TABLE IF NOT EXISTS domain_verification_history"));
    assert!(sql.contains("ALTER TABLE placements"));

    let m27 = m.iter().find(|mig| mig.version == 27).unwrap();
    let sql27 = m27.sql.as_ref();
    assert!(sql27.contains("public_site_id"));
    assert!(sql27.contains("placement_type"));
    assert!(sql27.contains("'image'"));

    let m28 = m.iter().find(|mig| mig.version == 28).unwrap();
    let sql28 = m28.sql.as_ref();
    assert!(sql28.contains("CREATE TABLE IF NOT EXISTS website_scans"));
}

#[tokio::test]
async fn openapi_document_includes_publisher_and_public_integration_paths() {
    let (app, _, _) = setup_test_app().await;
    let (st, doc) = send_json(&app, Method::GET, "/api-docs/openapi.json", None, None).await;
    assert_eq!(st, StatusCode::OK);
    let paths = doc["paths"].as_object().expect("openapi paths object");
    assert!(paths.contains_key("/api/v1/publishers/me"));
    assert!(paths.contains_key("/api/v1/publishers/websites"));
    assert!(paths.contains_key("/api/v1/publishers/websites/{id}/config"));
    assert!(paths.contains_key("/api/v1/publishers/websites/{id}/config/refresh"));
    assert!(paths.contains_key("/api/v1/publishers/websites/{id}/scan"));
    assert!(paths.contains_key("/api/v1/publishers/websites/{id}/scans"));
    assert!(paths.contains_key("/api/v1/publishers/websites/{id}/integration"));
    assert!(paths.contains_key("/api/v1/publishers/websites/{id}/integration/diagnostics"));
    assert!(paths.contains_key("/api/v1/public/integrations/{public_site_id}/config"));
    assert!(paths.contains_key("/api/v1/public/integrations/{public_site_id}/sdk.js"));
}

#[tokio::test]
async fn website_scanner_integration_bundle_diagnostics_and_public_sdk() {
    let (app, repo, verifiers) = setup_test_app().await;
    let org = Uuid::new_v4();

    // Unit check for HTML metadata extractor
    let meta = extract_html_metadata(
        r#"<!doctype html><html lang="en"><head>
        <title>  Rust   News  </title>
        <meta name="description" content="Developer tutorials and cloud API news">
        <script async src="https://api.example.com/api/v1/public/integrations/site_abc123/sdk.js"></script>
        </head><body>
        <div data-placement-id="plc-1"></div>
        <div data-placement-id="plc-2"></div>
        </body></html>"#,
        "site_abc123",
    );
    assert_eq!(meta.page_title.as_deref(), Some("Rust News"));
    assert_eq!(
        meta.meta_description.as_deref(),
        Some("Developer tutorials and cloud API news")
    );
    assert_eq!(meta.language.as_deref(), Some("en"));
    assert!(meta.detected_sdk);
    assert_eq!(meta.detected_placement_ids, vec!["plc-1", "plc-2"]);
    assert!(meta.detected_categories.contains(&"technology".to_string()));
    assert!(meta.detected_categories.contains(&"news".to_string()));

    // Register & verify website
    let (_, site_res) = send_json(
        &app,
        Method::POST,
        "/api/v1/publishers/websites",
        Some(org),
        Some(json!({
            "name": "Scanner Site",
            "domain": "scan.example.org",
            "category": "technology",
            "language": "en"
        })),
    )
    .await;
    let site_id = site_res["data"]["id"].as_str().unwrap().to_string();
    let public_site_id = site_res["data"]["public_site_id"]
        .as_str()
        .unwrap()
        .to_string();

    let (_, start_res) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{site_id}/verify"),
        Some(org),
        Some(json!({ "method": "dns_txt" })),
    )
    .await;
    let host = start_res["data"]["instructions"]["dns_host"]
        .as_str()
        .unwrap()
        .to_string();
    let token = start_res["data"]["instructions"]["dns_value"]
        .as_str()
        .unwrap()
        .to_string();
    verifiers
        .txt_records
        .write()
        .await
        .insert(host, vec![token]);
    send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{site_id}/verification/check"),
        Some(org),
        None,
    )
    .await;

    // Create enabled placement
    let (_, plc_res) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{site_id}/placements"),
        Some(org),
        Some(json!({
            "name": "Article Top",
            "placement_type": "article_top",
            "format": "banner",
            "width": 728,
            "height": 90,
            "responsive": true
        })),
    )
    .await;
    let plc_id = plc_res["data"]["id"].as_str().unwrap().to_string();

    // Diagnostics before scan => awaiting_sdk
    let (st_diag_before, diag_before) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/publishers/websites/{site_id}/integration/diagnostics"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_diag_before, StatusCode::OK);
    assert_eq!(diag_before["data"]["overall_status"], "awaiting_sdk");
    assert_eq!(diag_before["data"]["sdk_detected"], false);

    // Failed scan when site is unreachable records failed scan & audit log
    let (st_scan_fail, scan_fail) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{site_id}/scan"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_scan_fail, StatusCode::OK);
    assert_eq!(scan_fail["data"]["status"], "failed");

    // Successful scan detects SDK & placement slot
    verifiers.scanned_pages.write().await.insert(
        "https://scan.example.org/".to_string(),
        FetchedPage {
            final_url: "https://scan.example.org/".to_string(),
            status_code: 200,
            content_type: Some("text/html; charset=utf-8".to_string()),
            has_csp_header: true,
            body: format!(
                "<html lang=\"en\"><head><title>Scanner Site Home</title>\
                <script async src=\"http://localhost:8080/api/v1/public/integrations/{public_site_id}/sdk.js\"></script>\
                </head><body><div data-placement-id=\"{plc_id}\"></div></body></html>"
            ),
        },
    );
    let (st_scan_ok, scan_ok) = send_json(
        &app,
        Method::POST,
        &format!("/api/v1/publishers/websites/{site_id}/scan"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_scan_ok, StatusCode::OK);
    assert_eq!(scan_ok["data"]["status"], "completed");
    assert_eq!(scan_ok["data"]["page_title"], "Scanner Site Home");
    assert_eq!(scan_ok["data"]["detected_sdk"], true);
    assert_eq!(scan_ok["data"]["has_csp_header"], true);
    assert_eq!(
        scan_ok["data"]["detected_placement_ids"][0].as_str(),
        Some(plc_id.as_str())
    );

    // Scan history has 2 records
    let (st_scans, scans_body) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/publishers/websites/{site_id}/scans"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_scans, StatusCode::OK);
    assert_eq!(scans_body["data"].as_array().unwrap().len(), 2);

    // Diagnostics after scan => ready
    let (st_diag_after, diag_after) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/publishers/websites/{site_id}/integration/diagnostics"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_diag_after, StatusCode::OK);
    assert_eq!(diag_after["data"]["overall_status"], "ready");
    assert_eq!(diag_after["data"]["sdk_detected"], true);
    assert_eq!(diag_after["data"]["ad_delivery_enabled"], false);

    // Integration bundle provides snippets
    let (st_bundle, bundle) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/publishers/websites/{site_id}/integration"),
        Some(org),
        None,
    )
    .await;
    assert_eq!(st_bundle, StatusCode::OK);
    assert_eq!(bundle["data"]["public_site_id"], public_site_id);
    assert!(
        bundle["data"]["html_snippet"]
            .as_str()
            .unwrap()
            .contains(&public_site_id)
    );
    assert_eq!(
        bundle["data"]["placement_snippets"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(bundle["data"]["ad_delivery_enabled"], false);

    // Public sdk.js endpoint returns JavaScript without authentication
    let sdk_req = Request::builder()
        .method(Method::GET)
        .uri(format!(
            "/api/v1/public/integrations/{public_site_id}/sdk.js"
        ))
        .body(Body::empty())
        .unwrap();
    let sdk_resp = app.clone().oneshot(sdk_req).await.unwrap();
    assert_eq!(sdk_resp.status(), StatusCode::OK);
    let ct = sdk_resp
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(ct.contains("javascript"));
    let sdk_bytes = axum::body::to_bytes(sdk_resp.into_body(), 64 * 1024)
        .await
        .unwrap();
    let sdk_text = String::from_utf8(sdk_bytes.to_vec()).unwrap();
    assert!(sdk_text.contains(&public_site_id));
    assert!(sdk_text.contains("NorthstarAdNetwork"));
    assert!(sdk_text.contains("adDeliveryEnabled: false"));

    // Audit logs recorded both scan attempts
    let audits = repo.list_audit_logs(org).await.unwrap();
    assert!(audits.iter().any(|a| a.action == "website_scan_failed"));
    assert!(audits.iter().any(|a| a.action == "website_scanned"));
}

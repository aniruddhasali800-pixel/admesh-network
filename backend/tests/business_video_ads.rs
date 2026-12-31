use ad_network_backend::{
    api::extractors::DefaultPublisherAuthorizer,
    app,
    infrastructure::postgres::migrator,
    modules::{
        creatives::sanitize_original_filename,
        publishers::{repository::InMemoryPublisherRepository, service::PublisherService},
    },
    state::AppState,
};
use axum::{
    body::Body,
    http::{Method, Request, StatusCode},
};
use serde_json::{Value, json};
use std::sync::Arc;
use tower::ServiceExt;
use uuid::Uuid;

fn sample_mp4_bytes() -> Vec<u8> {
    // Minimal ISO BMFF header with ftyp box at [4..8] and "isom" major brand
    let mut buf = vec![0x00, 0x00, 0x00, 0x18];
    buf.extend_from_slice(b"ftypisom");
    buf.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    buf.extend_from_slice(b"isomiso2mp41");
    buf
}

fn sample_webm_bytes() -> Vec<u8> {
    vec![
        0x1A, 0x45, 0xDF, 0xA3, 0x9F, 0x42, 0x86, 0x81, 0x01, 0x42, 0xF7, 0x81, 0x01, 0x42, 0xF2,
        0x81,
    ]
}

async fn setup_app() -> axum::Router {
    let repo = Arc::new(InMemoryPublisherRepository::new());
    let service = PublisherService::new(repo);
    let auth = Arc::new(DefaultPublisherAuthorizer {
        allow_dev_auth: true,
        is_production: false,
        jwt_hs256_secret: None,
        expected_issuer: None,
    });
    app::build_app(AppState::for_testing(service, auth)).await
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
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, parsed)
}

#[tokio::test]
async fn business_video_ad_lifecycle_validation_isolation_and_streaming() {
    let app = setup_app().await;
    let org_a = Uuid::new_v4();
    let org_b = Uuid::new_v4();

    // Unauthenticated rejected
    let (st_unauth, _) = send_json(&app, Method::GET, "/api/v1/ads", None, None).await;
    assert_eq!(st_unauth, StatusCode::UNAUTHORIZED);

    // Invalid destination URL rejected
    for bad_url in [
        "javascript:alert(1)",
        "file:///etc/passwd",
        "http://localhost:3000",
        "http://169.254.169.254/latest",
    ] {
        let (st, _) = send_json(
            &app,
            Method::POST,
            "/api/v1/ads",
            Some(org_a),
            Some(json!({
                "title": "Bad Ad",
                "destination_url": bad_url
            })),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "expected {bad_url} rejected");
    }

    // Create draft ad
    let (st_create, created) = send_json(
        &app,
        Method::POST,
        "/api/v1/ads",
        Some(org_a),
        Some(json!({
            "title": "Launch Promo Video",
            "description": "15s product teaser",
            "destination_url": "https://brand.example.com/launch"
        })),
    )
    .await;
    assert_eq!(st_create, StatusCode::CREATED);
    assert_eq!(created["data"]["status"], "draft");
    assert_eq!(created["data"]["has_video"], false);
    let ad_id = created["data"]["id"].as_str().unwrap().to_string();

    // Cannot activate draft ad before video upload
    let (st_early_active, _) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/v1/ads/{ad_id}"),
        Some(org_a),
        Some(json!({ "status": "active" })),
    )
    .await;
    assert_eq!(st_early_active, StatusCode::BAD_REQUEST);

    // Spoofed non-video payload disguised as video/mp4 rejected with 415
    let spoof_req = Request::builder()
        .method(Method::PUT)
        .uri(format!("/api/v1/ads/{ad_id}/video"))
        .header("x-dev-org-id", org_a.to_string())
        .header("content-type", "video/mp4")
        .body(Body::from(b"<html>not a video</html>".to_vec()))
        .unwrap();
    let spoof_resp = app.clone().oneshot(spoof_req).await.unwrap();
    assert_eq!(spoof_resp.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);

    // Upload valid MP4 with traversal filename -> sanitized and status becomes ready
    let mp4 = sample_mp4_bytes();
    let upload_req = Request::builder()
        .method(Method::PUT)
        .uri(format!("/api/v1/ads/{ad_id}/video"))
        .header("x-dev-org-id", org_a.to_string())
        .header("content-type", "video/mp4")
        .header("x-file-name", "../../evil/promo.mp4")
        .body(Body::from(mp4.clone()))
        .unwrap();
    let upload_resp = app.clone().oneshot(upload_req).await.unwrap();
    assert_eq!(upload_resp.status(), StatusCode::OK);
    let upload_body: Value = serde_json::from_slice(
        &axum::body::to_bytes(upload_resp.into_body(), 1024 * 1024)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(upload_body["data"]["status"], "ready");
    assert_eq!(upload_body["data"]["has_video"], true);
    assert_eq!(upload_body["data"]["video_content_type"], "video/mp4");
    assert_eq!(upload_body["data"]["video_original_name"], "promo.mp4");

    // Cross-org isolation: Org B cannot read, patch, or delete Org A's ad
    for (method, path) in [
        (Method::GET, format!("/api/v1/ads/{ad_id}")),
        (Method::DELETE, format!("/api/v1/ads/{ad_id}")),
    ] {
        let (st, _) = send_json(&app, method, &path, Some(org_b), None).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
    }

    // Activate ad -> appears in public serve endpoint
    let (st_act, act_body) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/v1/ads/{ad_id}"),
        Some(org_a),
        Some(json!({ "status": "active" })),
    )
    .await;
    assert_eq!(st_act, StatusCode::OK);
    assert_eq!(act_body["data"]["status"], "active");

    let (st_serve, serve_body) =
        send_json(&app, Method::GET, "/api/v1/public/ads/serve", None, None).await;
    assert_eq!(st_serve, StatusCode::OK);
    assert_eq!(serve_body["data"].as_array().unwrap().len(), 1);
    assert_eq!(serve_body["data"][0]["id"], ad_id);

    // Public video stream returns exact MP4 bytes with nosniff header
    let stream_req = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/v1/public/ads/{ad_id}/video"))
        .body(Body::empty())
        .unwrap();
    let stream_resp = app.clone().oneshot(stream_req).await.unwrap();
    assert_eq!(stream_resp.status(), StatusCode::OK);
    assert_eq!(
        stream_resp
            .headers()
            .get("content-type")
            .unwrap()
            .to_str()
            .unwrap(),
        "video/mp4"
    );
    assert_eq!(
        stream_resp
            .headers()
            .get("x-content-type-options")
            .unwrap()
            .to_str()
            .unwrap(),
        "nosniff"
    );
    let streamed = axum::body::to_bytes(stream_resp.into_body(), 1024 * 1024)
        .await
        .unwrap();
    assert_eq!(streamed.as_ref(), mp4.as_slice());

    // Replace video with WebM bytes
    let webm = sample_webm_bytes();
    let webm_req = Request::builder()
        .method(Method::PUT)
        .uri(format!("/api/v1/ads/{ad_id}/video"))
        .header("x-dev-org-id", org_a.to_string())
        .header("content-type", "video/webm")
        .body(Body::from(webm))
        .unwrap();
    let webm_resp = app.clone().oneshot(webm_req).await.unwrap();
    assert_eq!(webm_resp.status(), StatusCode::OK);
    let webm_body: Value = serde_json::from_slice(
        &axum::body::to_bytes(webm_resp.into_body(), 1024 * 1024)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(webm_body["data"]["video_content_type"], "video/webm");

    // Delete ad removes it and public video returns 404
    let (st_del, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/v1/ads/{ad_id}"),
        Some(org_a),
        None,
    )
    .await;
    assert_eq!(st_del, StatusCode::OK);

    let (st_gone, _) = send_json(
        &app,
        Method::GET,
        &format!("/api/v1/public/ads/{ad_id}/video"),
        None,
        None,
    )
    .await;
    assert_eq!(st_gone, StatusCode::NOT_FOUND);
}

#[test]
fn filename_sanitization_and_migration_0029() {
    assert_eq!(
        sanitize_original_filename(Some("C:\\Users\\demo\\my ad (1).mp4")).as_deref(),
        Some("my ad 1.mp4")
    );
    assert_eq!(sanitize_original_filename(Some("   ")), None);

    let m = migrator();
    let versions: Vec<i64> = m.iter().map(|mig| mig.version).collect();
    assert!(
        versions.contains(&29),
        "expected 0029_business_video_ads migration"
    );
}

#[tokio::test]
async fn openapi_includes_business_video_ad_paths() {
    let app = setup_app().await;
    let (st, doc) = send_json(&app, Method::GET, "/api-docs/openapi.json", None, None).await;
    assert_eq!(st, StatusCode::OK);
    let paths = doc["paths"].as_object().unwrap();
    assert!(paths.contains_key("/api/v1/ads"));
    assert!(paths.contains_key("/api/v1/ads/{id}/video"));
    assert!(paths.contains_key("/api/v1/public/ads/serve"));
    assert!(paths.contains_key("/api/v1/public/ads/{id}/video"));
}

#[tokio::test]
async fn cors_preflight_allows_vercel_frontend_and_video_upload_headers() {
    let app = setup_app().await;
    let req = Request::builder()
        .method(Method::OPTIONS)
        .uri("/api/v1/ads/11111111-1111-4111-8111-111111111111/video")
        .header("origin", "https://admesh-network.vercel.app")
        .header("access-control-request-method", "PUT")
        .header(
            "access-control-request-headers",
            "content-type,x-dev-org-id,x-dev-publisher-name,x-file-name",
        )
        .body(Body::empty())
        .unwrap();
    let resp = app.oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers()
            .get("access-control-allow-origin")
            .unwrap()
            .to_str()
            .unwrap(),
        "https://admesh-network.vercel.app"
    );
}

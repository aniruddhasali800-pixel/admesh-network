use axum::{Json, Router, http::StatusCode, routing::post};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::api::response;

const DEMO_ORGANIZATION_ID: &str = "11111111-1111-4111-8111-111111111111";

#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct DemoLoginRequest {
    email: String,
    password: String,
}

#[derive(Debug, Serialize)]
struct DemoLoginResponse {
    token: String,
    expires_in: u64,
    email: String,
}

#[derive(Debug, Serialize)]
struct DemoTokenClaims {
    sub: String,
    org_id: String,
    email: String,
    name: String,
    exp: usize,
}

pub fn router() -> Router<crate::state::AppState> {
    Router::new().route("/demo", post(demo_login))
}

async fn demo_login(
    Json(body): Json<DemoLoginRequest>,
) -> Result<impl axum::response::IntoResponse, axum::response::Response> {
    let expected_email = std::env::var("DEMO_LOGIN_EMAIL").ok();
    let expected_password = std::env::var("DEMO_LOGIN_PASSWORD").ok();
    let jwt_secret = std::env::var("PUBLISHER_JWT_SECRET")
        .ok()
        .filter(|secret| !secret.trim().is_empty());

    let (Some(expected_email), Some(expected_password), Some(jwt_secret)) =
        (expected_email, expected_password, jwt_secret)
    else {
        return Err(crate::errors::error_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "demo_login_disabled",
            "Demo sign-in is not configured on the server.",
        ));
    };

    if body.email.trim().to_ascii_lowercase() != expected_email.trim().to_ascii_lowercase()
        || body.password != expected_password
    {
        return Err(crate::errors::error_response(
            StatusCode::UNAUTHORIZED,
            "invalid_credentials",
            "Email or password is incorrect.",
        ));
    }

    let lifetime_seconds = 12 * 60 * 60;
    let claims = DemoTokenClaims {
        sub: DEMO_ORGANIZATION_ID.to_string(),
        org_id: DEMO_ORGANIZATION_ID.to_string(),
        email: expected_email.trim().to_ascii_lowercase(),
        name: "AdMesh Demo Advertiser".to_string(),
        exp: (chrono::Utc::now().timestamp() as usize) + lifetime_seconds,
    };
    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(jwt_secret.as_bytes()),
    )
    .map_err(|_| {
        crate::errors::error_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "demo_login_failed",
            "Could not create a demo session.",
        )
    })?;

    Ok(response::json(
        StatusCode::OK,
        DemoLoginResponse {
            token,
            expires_in: lifetime_seconds as u64,
            email: claims.email,
        },
    ))
}

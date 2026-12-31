use crate::{
    errors::error_response, modules::publishers::service::PublisherPrincipal, state::AppState,
};
use async_trait::async_trait;
use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, StatusCode, request::Parts},
    response::Response,
};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AuthRejection {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
}

impl AuthRejection {
    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            code: "unauthorized",
            message: message.into(),
        }
    }
}

#[async_trait]
pub trait PublisherAuthorizer: Send + Sync {
    async fn authorize(&self, headers: &HeaderMap) -> Result<PublisherPrincipal, AuthRejection>;
}

#[derive(Debug, Deserialize)]
struct JwtClaims {
    sub: String,
    org_id: Option<String>,
    email: Option<String>,
    name: Option<String>,
}

/// Fail-closed authorizer for publisher routes.
/// - In production (`APP_ENV=production` or `prod`), requires a valid Bearer JWT verified against configured server secret.
/// - Only when `allow_dev_auth` is explicitly enabled and `APP_ENV` is not production, allows `x-dev-org-id` (+ optional `x-dev-user-id`) headers for local testing.
#[derive(Clone, Debug)]
pub struct DefaultPublisherAuthorizer {
    pub allow_dev_auth: bool,
    pub is_production: bool,
    pub jwt_hs256_secret: Option<String>,
    pub expected_issuer: Option<String>,
}

impl DefaultPublisherAuthorizer {
    pub fn from_env() -> Self {
        let app_env = std::env::var("APP_ENV")
            .unwrap_or_else(|_| "development".to_string())
            .to_ascii_lowercase();
        let is_production = matches!(app_env.as_str(), "production" | "prod");
        let allow_dev_auth = !is_production
            && matches!(
                std::env::var("DEV_PUBLISHER_AUTH").ok().as_deref(),
                Some("true" | "1")
            );
        let jwt_hs256_secret = std::env::var("PUBLISHER_JWT_SECRET")
            .ok()
            .filter(|s| !s.trim().is_empty());
        let expected_issuer = std::env::var("CLERK_ISSUER")
            .ok()
            .filter(|s| !s.trim().is_empty());

        Self {
            allow_dev_auth,
            is_production,
            jwt_hs256_secret,
            expected_issuer,
        }
    }

    fn verify_bearer(&self, token: &str) -> Result<PublisherPrincipal, AuthRejection> {
        let secret = self.jwt_hs256_secret.as_deref().ok_or_else(|| {
            AuthRejection::unauthorized("JWT verifier is not configured on the server")
        })?;

        let mut validation = Validation::new(Algorithm::HS256);
        if let Some(ref iss) = self.expected_issuer {
            validation.set_issuer(&[iss]);
        }

        let data = decode::<JwtClaims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &validation,
        )
        .map_err(|_| AuthRejection::unauthorized("invalid or expired bearer token"))?;

        let org_raw = data.claims.org_id.ok_or_else(|| {
            AuthRejection::unauthorized("token is missing organization membership claim")
        })?;
        let organization_id = Uuid::parse_str(&org_raw)
            .map_err(|_| AuthRejection::unauthorized("invalid organization identifier claim"))?;
        let user_id = Uuid::parse_str(&data.claims.sub).unwrap_or_else(|_| {
            let hash = crate::utils::crypto::sha256_bytes(data.claims.sub.as_bytes());
            let mut bytes = [0u8; 16];
            bytes.copy_from_slice(&hash[..16]);
            Uuid::from_bytes(bytes)
        });

        Ok(PublisherPrincipal {
            user_id,
            organization_id,
            display_name: data
                .claims
                .name
                .unwrap_or_else(|| "Publisher Account".to_string()),
            email: data.claims.email,
        })
    }
}

#[async_trait]
impl PublisherAuthorizer for DefaultPublisherAuthorizer {
    async fn authorize(&self, headers: &HeaderMap) -> Result<PublisherPrincipal, AuthRejection> {
        if let Some(auth_val) = headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
        {
            if let Some(token) = auth_val.strip_prefix("Bearer ") {
                return self.verify_bearer(token.trim());
            }
            return Err(AuthRejection::unauthorized(
                "Authorization header must use Bearer scheme",
            ));
        }

        if self.allow_dev_auth
            && !self.is_production
            && let Some(org_header) = headers.get("x-dev-org-id").and_then(|v| v.to_str().ok())
        {
            let organization_id = Uuid::parse_str(org_header.trim())
                .map_err(|_| AuthRejection::unauthorized("x-dev-org-id must be a valid UUID"))?;
            let user_id = headers
                .get("x-dev-user-id")
                .and_then(|v| v.to_str().ok())
                .and_then(|s| Uuid::parse_str(s.trim()).ok())
                .unwrap_or(organization_id);
            let display_name = headers
                .get("x-dev-publisher-name")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("Local Dev Publisher")
                .to_string();

            return Ok(PublisherPrincipal {
                user_id,
                organization_id,
                display_name,
                email: None,
            });
        }

        Err(AuthRejection::unauthorized(
            "authentication required for publisher endpoints",
        ))
    }
}

/// Authenticated publisher extractor injected into all `/publishers/*` handlers.
/// Never accepts publisher or organization IDs from request bodies or query strings.
pub struct AuthenticatedPublisher(pub PublisherPrincipal);

impl FromRequestParts<AppState> for AuthenticatedPublisher {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        state
            .publisher_authorizer
            .authorize(&parts.headers)
            .await
            .map(Self)
            .map_err(|rej| error_response(rej.status, rej.code, rej.message))
    }
}

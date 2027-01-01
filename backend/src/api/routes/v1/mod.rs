pub mod admin;
pub mod ads;
pub mod advertisers;
pub mod analytics;
pub mod billing;
pub mod campaigns;
pub mod categories;
pub mod clicks;
pub mod conversions;
pub mod creatives;
pub mod demo_auth;
pub mod domains;
pub mod earnings;
pub mod games;
pub mod health;
pub mod impressions;
pub mod invoices;
pub mod notifications;
pub mod organizations;
pub mod payments;
pub mod payouts;
pub mod placements;
pub mod publishers;
pub mod reports;
pub mod scans;
pub mod targeting;
pub mod transactions;
pub mod users;
pub mod wallets;
pub mod webhooks;
pub mod websites;
use crate::state::AppState;
use axum::{Router, routing::any};

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(health::router())
        .nest("/auth", demo_auth::router())
        .route("/me", any(crate::errors::not_implemented))
        .route("/organizations", any(crate::errors::not_implemented))
        .route("/advertisers", any(crate::errors::not_implemented))
        .nest("/publishers", publishers::router())
        .nest("/public/integrations", publishers::public_router())
        .route("/domains", any(crate::errors::not_implemented))
        .route("/websites", any(crate::errors::not_implemented))
        .route("/scans", any(crate::errors::not_implemented))
        .route("/games", any(crate::errors::not_implemented))
        .route("/placements", any(crate::errors::not_implemented))
        .route("/campaigns", any(crate::errors::not_implemented))
        .route("/creatives", any(crate::errors::not_implemented))
        .route("/targeting", any(crate::errors::not_implemented))
        .nest("/ads", ads::router())
        .nest("/public/ads", ads::public_router())
        .route("/impressions", any(crate::errors::not_implemented))
        .route("/clicks", any(crate::errors::not_implemented))
        .route("/conversions", any(crate::errors::not_implemented))
        .route("/payments", any(crate::errors::not_implemented))
        .route("/wallets", any(crate::errors::not_implemented))
        .route("/billing", any(crate::errors::not_implemented))
        .route("/invoices", any(crate::errors::not_implemented))
        .route("/transactions", any(crate::errors::not_implemented))
        .route("/earnings", any(crate::errors::not_implemented))
        .route("/payouts", any(crate::errors::not_implemented))
        .route("/analytics", any(crate::errors::not_implemented))
        .route("/notifications", any(crate::errors::not_implemented))
        .route("/reports", any(crate::errors::not_implemented))
        .route("/webhooks/clerk", any(crate::errors::not_implemented))
        .route("/admin", any(crate::errors::not_implemented))
}

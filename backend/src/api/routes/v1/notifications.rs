//! Feature route area reserved for a typed handler and service integration.
use crate::state::AppState;
use axum::{Router, routing::any};
pub fn router() -> Router<AppState> {
    Router::new().route("/", any(crate::errors::not_implemented))
}

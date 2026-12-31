use crate::{errors::not_implemented, state::AppState};
use axum::{Router, routing::any};
pub fn router() -> Router<AppState> {
    Router::new().route("/", any(not_implemented))
}

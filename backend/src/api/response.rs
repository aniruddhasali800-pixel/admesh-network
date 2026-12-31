use axum::{Json, http::StatusCode};
use serde::Serialize;
#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub data: T,
}
pub fn json<T: Serialize>(status: StatusCode, value: T) -> (StatusCode, Json<ApiResponse<T>>) {
    (status, Json(ApiResponse { data: value }))
}

use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};

use serde_json::json;

use tower_sessions::Session;

use crate::structs::{AuthRegistration, ServerState};

pub async fn registration_handler(
    State(_state): State<ServerState>,
    session: Session,
    Json(request): Json<AuthRegistration>,
) -> impl IntoResponse {
}

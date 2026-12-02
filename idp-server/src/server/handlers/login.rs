use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};

use serde_json::json;

use tower_sessions::Session;

use crate::structs::{AuthLogin, ServerState};

// API handlers

pub async fn login_handler(
    State(_state): State<ServerState>,
    session: Session,
    Json(request): Json<AuthLogin>,
) -> impl IntoResponse {
    println!("request: {:?}", request);
    // println!("state: {:?}", state);
    println!("session: {:?}", session);

    // call the state here then transaction for db

    (StatusCode::OK, Json(json!({ "test": "test" }))).into_response()
}

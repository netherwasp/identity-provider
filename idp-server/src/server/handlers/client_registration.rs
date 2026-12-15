// client_registration.rs
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use base64::prelude::*;
use serde_json::json;
use uuid::Uuid;

use crate::{
    structs::ServerState,
    utilities::{generate_rand, generate_ref},
};

pub async fn client_registration_handler(State(state): State<ServerState>) -> impl IntoResponse {
    let secret = BASE64_URL_SAFE_NO_PAD.encode(generate_ref());
    let secret_hash = BASE64_URL_SAFE_NO_PAD.encode(generate_rand(128));

    let result = sqlx::query_scalar::<_, String>(
        "INSERT INTO clients (client_name, client_secret) VALUES ($1, $2) RETURNING client_id::text",
    )
    .bind(format!("dev-client-{}", Uuid::now_v7()))
    .bind(secret_hash)
    .fetch_one(&state.database.pool)
    .await;

    match result {
        Ok(client_id) => (
            StatusCode::CREATED,
            Json(json!({ "client_id": client_id, "client_secret": secret })),
        )
            .into_response(),
        Err(e) => {
            tracing::error!("client registration failed: {e:?}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"type": "error", "message": "Internal error"})),
            )
                .into_response()
        }
    }
}

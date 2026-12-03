use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};

use serde_json::json;

use tower_sessions::Session;

use crate::{
    structs::{AuthRegistration, RegisteredAuthUser, ServerState},
    utilities::Salter,
};

pub async fn registration_handler(
    State(state): State<ServerState>,
    session: Session,
    Json(request): Json<AuthRegistration>,
) -> impl IntoResponse {
    tracing::info!("State: {state:?}");
    tracing::info!("Session: {session:?}");
    let pool = state.database.pool.clone();
    let user = match sqlx::query_as::<_, RegisteredAuthUser>(
        "SELECT user_id::text AS user_id, username, pass_hash FROM auth_users WHERE username = $1",
    )
    .bind(&request.username)
    .fetch_optional(&pool)
    .await
    {
        Ok(user) => user,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"message": format!("Database Error {e:?}")})),
            );
        }
    };

    if user.is_some() {
        return (
            StatusCode::CONFLICT,
            Json(json!({"message": "Username Already Taken"})),
        );
    }

    let salter = Salter::new().unwrap();
    let pass_hash = salter.hash(request.password).unwrap_or_default();

    match sqlx::query("INSERT INTO auth_users (username, pass_hash) VALUES ($1, $2)")
        .bind(&request.username)
        .bind(&pass_hash)
        .execute(&pool)
        .await
    {
        Ok(_) => {
            return (StatusCode::CREATED, Json(json!({"message": "Registered"})));
        }
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"message": format!("Database Error {e:?}")})),
            );
        }
    };
}

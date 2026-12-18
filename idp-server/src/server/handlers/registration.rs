use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};

use serde_json::json;

use tower_sessions::Session;

use crate::structs::{AuthRegistration, RegisteredAuthUser, RegisteredUserProfile, ServerState};

pub async fn registration_handler(
    State(state): State<ServerState>,
    session: Session,
    Json(request): Json<AuthRegistration>,
) -> impl IntoResponse {
    tracing::info!("State: {state:?}");
    tracing::info!("Session: {session:?}");
    let mut tx = match state.database.transact().await {
        Ok(tx) => tx,
        Err(e) => {
            return e;
        }
    };

    let conflicted_user = sqlx::query_as::<_, RegisteredAuthUser>(
        "SELECT user_id, username, pass_hash FROM auth_users WHERE username = $1",
    )
    .bind(&request.username)
    .fetch_optional(&mut *tx)
    .await;

    if let Ok(Some(_)) = conflicted_user {
        return (
            StatusCode::CONFLICT,
            Json(json!({"type":"error","message": "Username Already Taken"})),
        )
            .into_response();
    } else if let Err(e) = conflicted_user {
        tracing::error!("Database Error {e:?}");
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"type":"error","message": format!("Internal Error")})),
        )
            .into_response();
    }

    let pass_hash = match state.salter.hash(request.password) {
        Ok(h) => h,
        Err(e) => {
            tracing::error!("hash failed: {e}");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"type":"error","message":"Registration failed"})),
            )
                .into_response();
        }
    };

    let registered_auth_user = match sqlx::query_as::<_, RegisteredAuthUser>(
        "INSERT INTO auth_users (username, pass_hash) VALUES ($1, $2) RETURNING *",
    )
    .bind(&request.username)
    .bind(&pass_hash)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(user) => user,
        Err(e) => {
            tracing::error!("Database Error {e:?}");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"type":"error","message": format!("Internal Error")})),
            )
                .into_response();
        }
    };

    let registered_user_profile = match sqlx::query_as::<_, RegisteredUserProfile>(
        "INSERT INTO user_profile (user_id, email, given_name, family_name, contact) VALUES ($1, $2, $3, $4, $5) RETURNING email, email_verified, given_name, family_name, contact")
        .bind(registered_auth_user.user_id)
        .bind(request.email)
        .bind(request.given_name)
        .bind(request.family_name)
        .bind(request.contact)
        .fetch_one(&mut *tx)
        .await{
            Ok(user_profile) => user_profile,
            Err(e) if e.as_database_error().is_some_and(|d| d.is_unique_violation()) => {
                return (
                    StatusCode::CONFLICT,
                    Json(json!({"type":"error","message":"Email Already Registered"})),
                ).into_response();
            }
            Err(e) => {
            tracing::error!("Database Error {e:?}");
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"type":"error","message": format!("Internal Error")})),
                ).into_response();
            }
        };

    tracing::info!("User registered {}", registered_auth_user.username);
    tracing::info!("User registered {}", registered_user_profile.email);
    if let Err(e) = state.database.commit(tx).await {
        return e;
    }
    return (
        StatusCode::CREATED,
        Json(json!({"type":"registered","message": "User Registered Successfully."})),
    )
        .into_response();
}

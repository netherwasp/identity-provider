use std::{
    ops::Deref,
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};

use serde_json::{json};

use tower_sessions::Session;

use crate::structs::{AuthLogin, RegisteredAuthUser, RegisteredUserProfile, ServerState};

// API handlers

pub async fn login_handler(
    State(state): State<ServerState>,
    session: Session,
    Json(request): Json<AuthLogin>,
) -> impl IntoResponse {
    tracing::info!("State: {state:?}");
    tracing::info!("Session: {session:?}");
    let mut tx = match state.database.transact().await {
        Ok(tx) => tx,
        Err(e) => {
            return e;
        }
    };

    let found_user = sqlx::query_as::<_, RegisteredAuthUser>(
        "SELECT user_id, username, pass_hash FROM auth_users WHERE username = $1",
    )
    .bind(&request.username)
    .fetch_optional(&mut *tx)
    .await
    .unwrap()
    .unwrap_or_default();

    let authenticated_user = match state
        .salter
        .verify(request.password, found_user.clone().pass_hash)
    {
        Ok(true) => found_user.clone(),
        Ok(false) => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"type":"error","message":"Invalid username or password"})),
            ).into_response();
        }
        Err(e) => {
            tracing::error!("Database Error {e:?}");
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({"type":"error","message": format!("Internal Error")})),
            ).into_response();
        }
    };

    let id_token = match sqlx::query_as::<_, RegisteredUserProfile>(
        "SELECT email, email_verified, given_name, family_name, contact FROM user_profile WHERE user_id = $1",
    )
    .bind(authenticated_user.user_id)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(user_profile) => {
            let signer = state.signers.get("RS256").expect("Missing JWT Signer");
            
            let mut claims = json!(user_profile);
            claims["sub"] = json!(&authenticated_user.user_id);
            claims["auth_time"] = json!(SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs());

            let jwt = match signer.sign(claims){
                Ok(token) => token,
                Err(_) =>
                return ( StatusCode::INTERNAL_SERVER_ERROR, 
                    Json(json!({"type":"error","message": format!("Internal Error")})),
                ).into_response()
            };
            jwt
        },
        Err(e) => {
            tracing::error!("Database Error {e:?}");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"type":"error","message": format!("Internal Error")})),
            ).into_response();
        }
    };

    if let Err(e) = state.database.commit(tx).await {
        return e;
    }
    (StatusCode::OK, Json(json!({ "id_token": id_token }))).into_response()
}

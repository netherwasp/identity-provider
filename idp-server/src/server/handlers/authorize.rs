use axum::{
    Json,
    extract::{Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Redirect},
    serve::Serve,
};
use serde_json::json;

use tower_sessions::Session;

use crate::{
    structs::{AuthorizeQuery, ServerState},
    utilities::generate_ref,
};

pub async fn authorize_handler(
    State(mut state): State<ServerState>,
    session: Session,
    Query(query): Query<AuthorizeQuery>,
) -> impl IntoResponse {
    tracing::info!("Session: {session:?}");
    let mut tx = match state.database.transact().await {
        Ok(tx) => tx,
        Err(e) => {
            return e;
        }
    };
    let request_key = generate_ref();
    // verify client_id
    if sqlx::query_scalar::<_, String>(
        "SELECT client_id::text FROM clients WHERE client_id = $1::uuid",
    )
    .bind(query.client_id.clone())
    .fetch_one(&mut *tx)
    .await
    .is_err()
    {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({"message": "Unregistered Client"})),
        )
            .into_response();
    };

    state
        .handler_cache
        .set(
            request_key.clone(),
            serde_json::to_value(query).expect("Unable to Serialize"),
            5,
        )
        .ok();
    
    if let Err(e) = state.database.commit(tx).await {
        return e;
    }
    return Redirect::to(&format!("/auth/?req={request_key}")).into_response();
}

use axum::{
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
};

use axum_csrf::CsrfToken;
use tower_sessions::Session;

pub async fn csrf_handler(session: Session, token: CsrfToken) -> impl IntoResponse {
    println!("session: {:?}", session);

    let mut response_header = HeaderMap::new();
    match token.authenticity_token() {
        Ok(csrf_value) => {
            response_header.insert("X-CSRF-Token", csrf_value.parse().unwrap());
            Ok((response_header, StatusCode::NO_CONTENT).into_response())
        }
        Err(e) => Err((StatusCode::UNAUTHORIZED, format!("CSRF error: {:?}", e)).into_response()),
    }
}

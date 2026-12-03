use axum_csrf::CsrfConfig;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use crate::database::IdentityPool;

// Server State
#[derive(Debug, Clone)]
pub struct ServerState {
    pub csrf_config: CsrfConfig,
    pub database: IdentityPool,
}

// REQUEST STRUCT
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthLogin {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthRegistration {
    pub username: String,
    pub password: String,
    pub email: String,
    pub given_name: String,
    pub family_name: String,
    pub contact: String,
}

// POSTGRES SQL
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct RegisteredAuthUser {
    pub user_id: String,
    pub username: String,
    pub pass_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct RegisteredUserProfile {
    pub user_id: String,
    pub email: String,
    pub email_verified: bool,
    pub given_name: String,
    pub family_name: String,
    pub contact: String,
}

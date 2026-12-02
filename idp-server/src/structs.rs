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
    pub phone_number: String,
}

// POSTGRES SQL
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct RegisteredUser {
    
}

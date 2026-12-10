use std::sync::Arc;

use axum_csrf::CsrfConfig;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{database::IdentityPool, utilities::{Salter, Signer, TokenSigners}};

// Server State
#[derive(Debug, Clone)]
pub struct ServerState {
    pub csrf_config: CsrfConfig,
    pub database: IdentityPool,
    pub signers: TokenSigners,
    pub salter: Arc<Salter>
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
    pub user_id: Uuid,
    pub username: String,
    pub pass_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct RegisteredUserProfile {
    pub user_id: Uuid,
    pub email: String,
    pub email_verified: bool,
    pub given_name: String,
    pub family_name: String,
    pub contact: String,
}

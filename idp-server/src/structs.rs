use std::sync::Arc;

use axum_csrf::CsrfConfig;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::{
    database::{IdentityDatabase, IdentityPool},
    key_manager::KeyWorker,
    utilities::{Salter, TimedCache, TokenSigners},
};
// Server Environment
#[derive(Debug, Clone)]
pub struct ServerEnvironment {
    pub db: IdentityDatabase,
    pub key_worker: KeyWorker,
    pub discovery_path: &'static str,
    pub jwks_path: &'static str,
}

// Server State
#[derive(Debug, Clone)]
pub struct ServerState {
    pub csrf_config: CsrfConfig,
    pub database: IdentityPool,
    pub signers: TokenSigners,
    pub salter: Arc<Salter>,
    pub handler_cache: TimedCache,
    pub auth_cache: TimedCache,
}

// REQUEST STRUCT
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthorizeQuery {
    pub response_type: String,
    pub client_id: String,
    pub redirect_uri: String,
    pub scope: String,
    pub code_challenge: String,
    pub code_challenge_method: String,
    pub state: Option<String>,
    pub nonce: Option<String>,
}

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

impl Default for RegisteredAuthUser {
    fn default() -> Self {
        Self {
            user_id: Uuid::default(),
            username: "".to_string(),
            pass_hash: "".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct RegisteredUserProfile {
    pub email: String,
    pub email_verified: bool,
    pub given_name: String,
    pub family_name: String,
    pub contact: String,
}

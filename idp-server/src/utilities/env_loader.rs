use dotenvy::dotenv;
use std::env;

use crate::{database::IdentityDatabase, key_manager::KeyWorker, structs::ServerEnvironment};

pub fn env_loader() -> ServerEnvironment {
    dotenv().expect(".env file not found");
    let db = IdentityDatabase {
        super_admin_url: env::var("SUPER_ADMIN_URL").expect("Missing SUPER_ADMIN_URL"),
        idp_admin_url: Some(env::var("IDP_ADMIN_URL").expect("Missing IDP_ADMIN_URL")),
    };
    let key_path = Box::leak(
        env::var("KEY_PATH")
            .expect("Missing KEY_PATH")
            .into_boxed_str(),
    );
    let discovery_path = Box::leak(format!("./config/discovery.json").into_boxed_str());
    tracing::info!(
        "jwks path: {discovery_path} exists={}",
        std::path::Path::new(&discovery_path).exists()
    );
    let jwks_path = Box::leak(format!("{key_path}/jwks.json").into_boxed_str());
    tracing::info!(
        "jwks path: {jwks_path} exists={}",
        std::path::Path::new(jwks_path).exists()
    );

    let key_worker = KeyWorker::new(
        key_path,
        vec!["RS256", "ES256", "HS256", "RSA-OAEP-256", "A128KW"],
    );
    let _ = key_worker.generate();

    ServerEnvironment {
        db,
        key_worker,
        discovery_path,
        jwks_path,
    }
}

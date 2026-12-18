use std::{error, path::PathBuf};

use axum::{
    Json,
    body::Body,
    http::{Response, StatusCode},
    response::IntoResponse,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgPool, migrate::Migrator, postgres::PgPoolOptions};
use url::Url;

// CONFIG LOADER
#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub migrations_dir: PathBuf,
}

impl DatabaseConfig {
    pub fn load(path: &str) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("Config read error ({path}): {e}"))?;
        serde_json::from_str(&raw).map_err(|e| format!("Config parse error: {e}"))
    }
}

#[derive(Debug, Clone)]
pub struct IdentityDatabase {
    pub super_admin_url: String,
    pub idp_admin_url: Option<String>,
}

impl IdentityDatabase {
    // pub async fn session_store(&self)

    pub async fn idp_db_init(&mut self) -> Result<Self, String> {
        let super_admin_pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(self.super_admin_url.as_str())
            .await
            .map_err(|e| format!("Error: {:?}", e))?;

        let url = Url::parse(self.idp_admin_url.clone().unwrap().as_str()).expect("Invalid Url");
        let username = url.username().to_string();
        let password = url.password().unwrap_or_default().to_string();
        let db_name = url.path().trim_start_matches('/').to_string();

        if !sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = $1)",
        )
        .bind(username.clone())
        .fetch_one(&super_admin_pool)
        .await
        .unwrap()
        {
            sqlx::query(AssertSqlSafe(format!(
                "CREATE USER {username} WITH PASSWORD '{password}';
                ALTER USER {username} WITH CREATEDB;"
            )))
            .execute(&super_admin_pool)
            .await
            .map_err(|e| format!("Error: {:?}", e))?;
        };

        if !sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (SELECT 1 FROM pg_database WHERE datname = $1)",
        )
        .bind(db_name.clone())
        .fetch_one(&super_admin_pool)
        .await
        .unwrap()
        {
            sqlx::query(AssertSqlSafe(format!(
                "CREATE DATABASE {db_name} OWNER {username};"
            )))
            .execute(&super_admin_pool)
            .await
            .map_err(|e| format!("Error: {:?}", e))?;
        }

        let _ = super_admin_pool.close();
        Ok(Self {
            super_admin_url: self.super_admin_url.clone(),
            idp_admin_url: self.idp_admin_url.clone(),
        })
    }

    pub async fn idp_admin_connect(&self) -> Result<IdentityPool, String> {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(self.idp_admin_url.clone().unwrap_or_default().as_str())
            .await
            .map_err(|e| format!("Error: {:?}", e))?;

        let config = DatabaseConfig::load("./config/database_configuration.json")?;

        let migrator = Migrator::new(std::path::Path::new(config.migrations_dir.as_path()))
            .await
            .map_err(|e| format!("Failed to load config: {e:?}"))?;
        if let Err(e) = migrator.run(&pool).await {
            tracing::error!("Migration Error: {e:?}");
            return Err(format!("Migration Error: {e:?}"));
        }
        tracing::info!("Database Created Successfully!");
        Ok(IdentityPool { pool: pool })
    }
}

// Database Transactions
#[derive(Debug, Clone)]
pub struct IdentityPool {
    pub pool: PgPool,
}

impl IdentityPool {
    pub async fn transact(&self) -> Result<sqlx::Transaction<'_, sqlx::Postgres>, Response<Body>> {
        match self.pool.begin().await {
            Ok(tx) => Ok(tx),
            Err(e) => {
                tracing::error!("Database Error {e:?}");
                Err((
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"type":"error","message":"Internal Error"})),
                )
                    .into_response())
            }
        }
    }
    pub async fn commit(
        &self,
        tx: sqlx::Transaction<'_, sqlx::Postgres>,
    ) -> Result<(), Response<Body>> {
        tx.commit().await.map_err(|e| {
            tracing::error!("Database Error {e:?}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"type":"error","message":"Internal Error"})),
            )
                .into_response()
        })
    }

    // pub async fn create_user(&self) -> Result<Value, String> {
    //     let transaction = self.pool.begin().await.map_err(|e| format!("{e}"))?;
    //     Ok(json!({}))
    // }
}

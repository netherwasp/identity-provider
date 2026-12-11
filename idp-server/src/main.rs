use axum::{
    Router,
    http::{HeaderName, HeaderValue, Method, header},
    routing::{get, post},
};
use axum_csrf::{CsrfConfig, CsrfLayer};
use base64::{Engine as _, engine::general_purpose::STANDARD_NO_PAD};
use idp_server::{
    database::IdentityDatabase,
    key_manager::KeyWorker,
    server::handlers::{csrf_handler, login_handler, registration_handler},
    structs::ServerState,
    utilities::{Salter, TokenSigners},
};
use sha3::{Digest, Sha3_256};
use time::Duration;
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_sessions::SessionManagerLayer;
use tower_sessions_sqlx_store::PostgresStore;

use dotenvy::dotenv;
use std::{env, sync::Arc};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let csrf_header = HeaderName::from_static("x-csrf-token");
    let origins = [
        "http://127.0.0.1:3000".parse::<HeaderValue>().unwrap(),
        "http://localhost:4200".parse::<HeaderValue>().unwrap(),
        "http://127.0.0.1:4200".parse::<HeaderValue>().unwrap(),
    ];
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(origins))
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([
            header::CONTENT_TYPE,
            header::AUTHORIZATION,
            header::ACCEPT,
            header::COOKIE,
            header::SET_COOKIE,
            csrf_header.clone(),
        ])
        .expose_headers([csrf_header])
        .allow_credentials(true);

    // let cors = CorsLayer::new()
    //     .allow_origin(Any)
    //     .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
    //     .allow_headers([
    //         header::CONTENT_TYPE,
    //         header::AUTHORIZATION,
    //         header::ACCEPT,
    //         header::COOKIE,
    //         header::SET_COOKIE,
    //     ]);

    dotenv().expect(".env file not found");

    let mut db = IdentityDatabase {
        super_admin_url: env::var("SUPER_ADMIN_URL").expect("Missing SUPER_ADMIN_URL"),
        idp_admin_url: Some(env::var("IDP_ADMIN_URL").expect("Missing IDP_ADMIN_URL")),
    };

    let key_path = Box::leak(
        env::var("KEY_PATH")
            .expect("Missing KEY_PATH")
            .into_boxed_str(),
    );
    let key_worker = KeyWorker::new(
        key_path,
        vec!["RS256", "ES256", "HS256", "RSA-OAEP-256", "A128KW"],
    );
    let _ = key_worker.generate();

    let state = ServerState {
        csrf_config: CsrfConfig::default()
            .with_http_only(true)
            .with_lifetime(Duration::days(1))
            .with_cookie_len(1024)
            .with_cookie_path("/"),
        database: db
            .idp_db_init()
            .await
            .unwrap()
            .idp_admin_connect()
            .await
            .unwrap(),
        signers: TokenSigners::new(&key_worker, ["RS256", "ES256"])
            .unwrap_or_else(|e| panic!("failed to build token signers: {e}")),
        salter: Arc::new(Salter::new().unwrap()),
    };

    let session_store = PostgresStore::new(state.database.pool.clone());
    let _ = session_store.migrate().await;

    let session_layer = SessionManagerLayer::new(session_store).with_secure(false);

    let auth_service = ServiceBuilder::new().service(
        ServeDir::new("src/priv/auth_service/browser")
            .fallback(ServeFile::new("src/priv/auth_service/browser/index.html")),
    );

    tracing::info!("state {:?}", state);
    let app = Router::new()
        .nest_service("/auth", auth_service)
        .route("/api/auth/register", post(registration_handler))
        .route("/api/auth/login", post(login_handler))
        .route("/csrf", get(csrf_handler))
        .with_state(state.clone())
        .layer(CsrfLayer::new(state.csrf_config.clone()))
        .layer(session_layer)
        // layer for database
        .layer(cors);

    let addr = "127.0.0.1:3000";
    tracing::info!("Listening on http://{}", addr);

    let listener = TcpListener::bind(addr).await.unwrap();

    // testing password Salter
    // let salter = Salter::new().unwrap();
    // salter.test();
    axum::serve(listener, app).await.unwrap();
}

// Middlewares

pub mod auth;
pub mod config;
pub mod error;
pub mod multiplayer;
pub mod routes;

use std::{path::PathBuf, sync::Arc};

use axum::{
    Router,
    http::{HeaderValue, Method, header},
};
use sqlx::PgPool;
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use crate::{auth::hash_password, config::AppConfig, multiplayer::RoomManager};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: AppConfig,
    pub rooms: Arc<RoomManager>,
}

impl AppState {
    pub fn new(pool: PgPool, config: AppConfig) -> Self {
        let rooms = RoomManager::new(pool.clone());
        Self {
            pool,
            config,
            rooms,
        }
    }
}

pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

pub async fn bootstrap_admin(pool: &PgPool, config: &AppConfig) -> Result<(), sqlx::Error> {
    let existing = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM admin_users WHERE username = $1",
    )
    .bind(&config.admin_username)
    .fetch_one(pool)
    .await?;

    if existing == 0 {
        let password_hash = hash_password(&config.admin_password)
            .expect("bootstrap admin password hashing must succeed");
        sqlx::query(
            r#"
            INSERT INTO admin_users (username, password_hash, role)
            VALUES ($1, $2, 'SUPER_ADMIN')
            ON CONFLICT (username) DO NOTHING
            "#,
        )
        .bind(&config.admin_username)
        .bind(&password_hash)
        .execute(pool)
        .await?;

        tracing::info!(
            username = %config.admin_username,
            "Bootstrapped initial administrator account"
        );
    }

    Ok(())
}

pub fn build_router(state: AppState) -> Router {
    let static_dir = PathBuf::from(&state.config.static_dir);
    let index_file = static_dir.join("index.html");

    let spa_service = ServeDir::new(&static_dir).fallback(ServeFile::new(index_file));

    let cors = CorsLayer::new()
        .allow_origin([
            HeaderValue::from_static("http://127.0.0.1:8080"),
            HeaderValue::from_static("http://localhost:8080"),
            HeaderValue::from_static("http://127.0.0.1:8085"),
            HeaderValue::from_static("http://localhost:8085"),
            HeaderValue::from_static("http://127.0.0.1:3000"),
            HeaderValue::from_static("http://localhost:3000"),
        ])
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
        .allow_credentials(true);

    Router::new()
        .merge(routes::students::student_routes())
        .merge(routes::admin::admin_routes())
        .merge(routes::rooms::room_routes())
        .merge(routes::ws::ws_routes())
        .fallback_service(spa_service)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

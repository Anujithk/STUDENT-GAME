use std::{net::TcpStream, path::Path, process::Command, time::Duration};

use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use sba_server::{AppState, bootstrap_admin, build_router, config::AppConfig, run_migrations};

fn ensure_local_dev_postgres(database_url: &str) {
    if !database_url.contains("127.0.0.1:55432") {
        return;
    }
    let pg_data = Path::new(".local/pgdata");
    if !pg_data.join("PG_VERSION").exists() {
        return;
    }
    if TcpStream::connect_timeout(
        &"127.0.0.1:55432".parse().expect("valid loopback addr"),
        Duration::from_millis(250),
    )
    .is_ok()
    {
        return;
    }

    let pg_ctl = r"C:\Program Files\PostgreSQL\18\bin\pg_ctl.exe";
    if !Path::new(pg_ctl).exists() {
        return;
    }

    tracing::info!("Starting project-local PostgreSQL dev cluster on 127.0.0.1:55432");
    match Command::new(pg_ctl)
        .args(["-D", ".local/pgdata", "-l", ".local/pg.log", "start"])
        .status()
    {
        Ok(status) if status.success() => {
            tracing::info!("Project-local PostgreSQL dev cluster started");
        }
        Ok(status) => {
            tracing::warn!(%status, "pg_ctl exited with non-zero status");
        }
        Err(err) => {
            tracing::warn!(error = ?err, "Could not launch pg_ctl for local dev cluster");
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "sba_server=debug,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::from_env();
    tracing::info!(addr = %config.server_addr, "Starting Student Battle Arena server");

    ensure_local_dev_postgres(&config.database_url);

    let pool = PgPoolOptions::new()
        .max_connections(20)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&config.database_url)
        .await?;

    run_migrations(&pool).await?;
    bootstrap_admin(&pool, &config).await?;

    let state = AppState::new(pool, config.clone());
    if let Err(err) = state.rooms.load_existing_rooms().await {
        tracing::warn!(error = ?err, "Failed to reload existing waiting rooms from DB");
    }

    let app = build_router(state);

    let listener = tokio::net::TcpListener::bind(&config.server_addr).await?;
    tracing::info!("Listening on http://{}", config.server_addr);
    axum::serve(listener, app).await?;

    Ok(())
}

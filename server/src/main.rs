//! reading_book_server — axum 백엔드 (포트 8100).
//!
//! 단일 난독화 게이트웨이(`/q`, `/u`)로만 API 를 노출한다.

mod auth;
mod books;
mod config;
mod envelope;
mod error;
mod pdf;
mod state;

use std::path::PathBuf;

use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post},
    Router,
};
use sqlx::sqlite::SqlitePoolOptions;
use tokio::net::TcpListener;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

use crate::config::Config;
use crate::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,reading_book_server=debug".into()),
        )
        .init();

    let cfg = Config::from_env()?;

    std::fs::create_dir_all("data")?;
    let upload_dir = PathBuf::from("data/uploads");
    std::fs::create_dir_all(&upload_dir)?;

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&cfg.database_url)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;

    let state = AppState::new(pool, &cfg, upload_dir);

    if let Err(e) = auth::seed_mock_user(&state).await {
        tracing::error!("목업 시드 실패: {e}");
    }

    let app = Router::new()
        .route("/q", post(envelope::gateway))
        .route("/u", post(envelope::upload))
        .route("/healthz", get(|| async { "ok" }))
        .layer(DefaultBodyLimit::max(64 * 1024 * 1024))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = TcpListener::bind(&cfg.bind).await?;
    tracing::info!("reading_book_server listening on {}", cfg.bind);
    axum::serve(listener, app).await?;
    Ok(())
}

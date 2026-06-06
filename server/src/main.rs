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
#[cfg(test)]
mod testutil;

use std::path::PathBuf;
use std::str::FromStr;

use axum::{
    extract::DefaultBodyLimit,
    routing::{get, post},
    Router,
};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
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

    // foreign_keys 를 켜야 ON DELETE CASCADE 가 동작한다(SQLite 기본 OFF).
    let connect_opts = SqliteConnectOptions::from_str(&cfg.database_url)?
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(connect_opts)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;

    let state = AppState::new(pool, &cfg, upload_dir);

    if let Err(e) = auth::seed_mock_user(&state).await {
        tracing::error!("목업 시드 실패: {e}");
    }

    let app = Router::new()
        // 봉투 게이트웨이는 작은 본문만 허용(DoS 표면 축소)
        .route(
            "/q",
            post(envelope::gateway).layer(DefaultBodyLimit::max(512 * 1024)),
        )
        // 업로드만 큰 본문 허용(PDF)
        .route(
            "/u",
            post(envelope::upload).layer(DefaultBodyLimit::max(64 * 1024 * 1024)),
        )
        .route("/healthz", get(|| async { "ok" }))
        // CORS permissive + 0.0.0.0 바인드는 개발(Expo Go 실기기 LAN 접속) 편의용.
        // 운영 전환 시 허용 오리진 화이트리스트 + 127.0.0.1 바인드로 제한할 것.
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = TcpListener::bind(&cfg.bind).await?;
    tracing::info!("reading_book_server listening on {}", cfg.bind);
    axum::serve(listener, app).await?;
    Ok(())
}

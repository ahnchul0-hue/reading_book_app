//! 공유 애플리케이션 상태.

use std::path::PathBuf;
use std::sync::Arc;

use sqlx::SqlitePool;

use crate::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub jwt_secret: Arc<String>,
    pub envelope_key: Arc<[u8; 32]>,
    pub upload_dir: PathBuf,
}

impl AppState {
    pub fn new(pool: SqlitePool, cfg: &Config, upload_dir: PathBuf) -> Self {
        Self {
            pool,
            jwt_secret: Arc::new(cfg.jwt_secret.clone()),
            envelope_key: Arc::new(cfg.envelope_key),
            upload_dir,
        }
    }
}

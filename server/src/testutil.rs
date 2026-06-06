//! 테스트 공용 헬퍼: in-memory SQLite + 더미 시크릿으로 격리된 AppState 구성.
//!
//! 외부 의존(1Password/네트워크/실 DB) 없이 단위·통합 테스트가 재현 가능하도록 한다.
#![allow(dead_code)]

use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

use crate::state::AppState;

static SEQ: AtomicU64 = AtomicU64::new(0);

/// 격리된 in-memory DB + 마이그레이션 적용 + 더미 시크릿 AppState.
pub async fn test_state() -> AppState {
    // in-memory 는 커넥션마다 별도 DB → 단일 커넥션 풀로 고정해 상태를 공유한다.
    let opts = SqliteConnectOptions::from_str("sqlite::memory:")
        .unwrap()
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(opts)
        .await
        .unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();

    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let upload_dir = std::env::temp_dir().join(format!("rb_test_{}_{n}", std::process::id()));

    AppState {
        pool,
        jwt_secret: Arc::new("test-secret-0123456789abcdef0123456789abcdef".to_string()),
        envelope_key: Arc::new([7u8; 32]),
        upload_dir,
    }
}

/// users 행 직접 삽입(argon2 해시 포함).
pub async fn seed_user(state: &AppState, id: &str, password: &str) {
    let hash = crate::auth::hash_password(password).unwrap();
    sqlx::query("INSERT INTO users (id, password_hash) VALUES (?, ?)")
        .bind(id)
        .bind(&hash)
        .execute(&state.pool)
        .await
        .unwrap();
}

/// books 행 직접 삽입(page_count=3 고정).
pub async fn seed_book(state: &AppState, book_id: &str, user_id: &str, title: &str) {
    sqlx::query(
        "INSERT INTO books (id, user_id, title, filename, pdf_path, page_count) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(book_id)
    .bind(user_id)
    .bind(title)
    .bind("f.pdf")
    .bind("/tmp/none.pdf")
    .bind(3i64)
    .execute(&state.pool)
    .await
    .unwrap();
}

//! 인증: argon2 비밀번호 해시 + JWT.

use argon2::password_hash::{
    rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
};
use argon2::Argon2;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::error::{AppError, AppResult};
use crate::state::AppState;

const TOKEN_TTL_SECS: i64 = 60 * 60 * 24 * 30; // 30일

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: i64,
}

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("argon2 hash: {e}")))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

pub fn issue_token(state: &AppState, user_id: &str) -> AppResult<String> {
    let claims = Claims {
        sub: user_id.to_string(),
        exp: now_secs() + TOKEN_TTL_SECS,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(state.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("jwt encode: {e}")))
}

fn verify_token(state: &AppState, token: &str) -> AppResult<String> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &Validation::new(Algorithm::HS256),
    )
    .map_err(|_| AppError::Unauthorized)?;
    Ok(data.claims.sub)
}

/// 봉투의 token 으로부터 user_id 추출(인증 필수 op 용).
pub fn require_user(state: &AppState, token: &Option<String>) -> AppResult<String> {
    let token = token.as_deref().ok_or(AppError::Unauthorized)?;
    verify_token(state, token)
}

fn extract_credentials(data: &Value) -> AppResult<(String, String)> {
    let id = data
        .get("id")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::BadRequest("id 누락".into()))?
        .to_string();
    let password = data
        .get("password")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::BadRequest("password 누락".into()))?
        .to_string();
    Ok((id, password))
}

/// op "s": 회원가입.
pub async fn op_signup(state: &AppState, data: Value) -> AppResult<Value> {
    let (id, password) = extract_credentials(&data)?;
    let exists: Option<(String,)> = sqlx::query_as("SELECT id FROM users WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.pool)
        .await?;
    if exists.is_some() {
        return Err(AppError::Conflict("이미 존재하는 ID".into()));
    }
    let hash = hash_password(&password)?;
    sqlx::query("INSERT INTO users (id, password_hash) VALUES (?, ?)")
        .bind(&id)
        .bind(&hash)
        .execute(&state.pool)
        .await?;
    let token = issue_token(state, &id)?;
    Ok(json!({ "id": id, "token": token }))
}

/// op "l": 로그인.
pub async fn op_login(state: &AppState, data: Value) -> AppResult<Value> {
    let (id, password) = extract_credentials(&data)?;
    let row: Option<(String,)> = sqlx::query_as("SELECT password_hash FROM users WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.pool)
        .await?;
    let hash = row.ok_or(AppError::Unauthorized)?.0;
    if !verify_password(&password, &hash) {
        return Err(AppError::Unauthorized);
    }
    let token = issue_token(state, &id)?;
    Ok(json!({ "id": id, "token": token }))
}

/// 목업 계정 시드 (없으면 생성). ID=ahnchul0 / PW=ahnchul1
pub async fn seed_mock_user(state: &AppState) -> AppResult<()> {
    let id = "ahnchul0";
    let exists: Option<(String,)> = sqlx::query_as("SELECT id FROM users WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.pool)
        .await?;
    if exists.is_none() {
        let hash = hash_password("ahnchul1")?;
        sqlx::query("INSERT INTO users (id, password_hash) VALUES (?, ?)")
            .bind(id)
            .bind(&hash)
            .execute(&state.pool)
            .await?;
        tracing::info!("목업 계정 시드: {id}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_hash_verify() {
        let h = hash_password("ahnchul1").unwrap();
        assert!(verify_password("ahnchul1", &h));
        assert!(!verify_password("wrong", &h));
    }
}

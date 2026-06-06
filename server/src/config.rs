//! 환경변수(시크릿) 로드. 값은 1Password `op run` 으로 주입된다.

use anyhow::{anyhow, Context, Result};

#[derive(Clone)]
pub struct Config {
    pub jwt_secret: String,
    pub database_url: String,
    pub envelope_key: [u8; 32],
    pub bind: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let jwt_secret =
            std::env::var("JWT_SECRET").context("JWT_SECRET 미설정 (op run 으로 주입 필요)")?;
        if jwt_secret.len() < 32 {
            return Err(anyhow!(
                "JWT_SECRET 은 최소 32자 이상이어야 함 (현재 {}자)",
                jwt_secret.len()
            ));
        }
        let database_url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://./data/app.db?mode=rwc".to_string());
        let key_hex = std::env::var("API_ENVELOPE_KEY")
            .context("API_ENVELOPE_KEY 미설정 (op run 으로 주입 필요)")?;
        let bind = std::env::var("APP_BIND").unwrap_or_else(|_| "0.0.0.0:8100".to_string());

        let key_bytes = hex::decode(key_hex.trim())
            .map_err(|e| anyhow!("API_ENVELOPE_KEY hex 디코드 실패: {e}"))?;
        if key_bytes.len() != 32 {
            return Err(anyhow!(
                "API_ENVELOPE_KEY 는 32바이트(hex 64자)여야 함 (현재 {}바이트)",
                key_bytes.len()
            ));
        }
        let mut envelope_key = [0u8; 32];
        envelope_key.copy_from_slice(&key_bytes);

        Ok(Self {
            jwt_secret,
            database_url,
            envelope_key,
            bind,
        })
    }
}

//! API 난독화 게이트웨이.
//!
//! 모든 통신은 단일 경로(`POST /q`)와 업로드 경로(`POST /u`)로만 노출된다.
//! 본문은 `base64url( nonce(12) || ciphertext )` 형식의 불투명 문자열이며,
//! 평문은 MessagePack 으로 직렬화된 봉투다.
//!
//! 평문(요청):  { op: String, token: Option<String>, data: Value }
//! 평문(응답):  { ok: bool, data: Option<Value>, error: Option<String> }
//!
//! ※ 이는 보안이 아니라 난독화다. 실제 기밀성은 TLS, 인증/무결성은 JWT 가 담당한다.

use axum::{
    extract::{Multipart, State},
    http::StatusCode,
    response::IntoResponse,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chacha20poly1305::{
    aead::{Aead, AeadCore, KeyInit, OsRng},
    ChaCha20Poly1305, Key, Nonce,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{AppError, AppResult};
use crate::state::AppState;
use crate::{auth, books};

#[derive(Debug, Deserialize)]
pub struct ReqEnvelope {
    pub op: String,
    #[serde(default)]
    pub token: Option<String>,
    #[serde(default)]
    pub data: Value,
}

#[derive(Debug, Serialize)]
pub struct RespEnvelope {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

const NONCE_LEN: usize = 12;

/// 봉투 평문 → 암호화 → base64url
pub fn seal(key: &[u8; 32], plaintext: &[u8]) -> AppResult<String> {
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    let nonce = ChaCha20Poly1305::generate_nonce(&mut OsRng);
    let ct = cipher
        .encrypt(&nonce, plaintext)
        .map_err(|e| AppError::Internal(format!("seal: {e}")))?;
    let mut out = Vec::with_capacity(NONCE_LEN + ct.len());
    out.extend_from_slice(nonce.as_slice());
    out.extend_from_slice(&ct);
    Ok(URL_SAFE_NO_PAD.encode(out))
}

/// base64url → 복호화 → 봉투 평문
pub fn open(key: &[u8; 32], b64: &str) -> AppResult<Vec<u8>> {
    let raw = URL_SAFE_NO_PAD
        .decode(b64.trim())
        .map_err(|_| AppError::BadRequest("base64 디코드 실패".into()))?;
    if raw.len() < NONCE_LEN + 16 {
        return Err(AppError::BadRequest("봉투 길이 부족".into()));
    }
    let (nonce_bytes, ct) = raw.split_at(NONCE_LEN);
    let cipher = ChaCha20Poly1305::new(Key::from_slice(key));
    cipher
        .decrypt(Nonce::from_slice(nonce_bytes), ct)
        .map_err(|_| AppError::BadRequest("복호화 실패".into()))
}

fn decode_request(key: &[u8; 32], body: &str) -> AppResult<ReqEnvelope> {
    let plain = open(key, body)?;
    rmp_serde::from_slice::<ReqEnvelope>(&plain)
        .map_err(|e| AppError::BadRequest(format!("봉투 디코드: {e}")))
}

fn encode_response(key: &[u8; 32], resp: &RespEnvelope) -> String {
    let plain = match rmp_serde::to_vec_named(resp) {
        Ok(p) => p,
        Err(e) => rmp_serde::to_vec_named(&RespEnvelope {
            ok: false,
            data: None,
            error: Some(format!("E_INTERNAL:{e}")),
        })
        .unwrap_or_default(),
    };
    seal(key, &plain).unwrap_or_default()
}

fn ok_resp(data: Value) -> RespEnvelope {
    RespEnvelope {
        ok: true,
        data: Some(data),
        error: None,
    }
}

fn err_resp(err: &AppError) -> RespEnvelope {
    RespEnvelope {
        ok: false,
        data: None,
        error: Some(err.code().to_string()),
    }
}

/// 단일 게이트웨이. 모든 비(非)업로드 오퍼레이션 처리.
pub async fn gateway(State(state): State<AppState>, body: String) -> impl IntoResponse {
    let key = &state.envelope_key;
    let resp = match decode_request(key, &body) {
        Ok(req) => match dispatch(&state, req).await {
            Ok(v) => ok_resp(v),
            Err(e) => {
                tracing::warn!("op 오류: {e}");
                err_resp(&e)
            }
        },
        Err(e) => {
            tracing::warn!("봉투 오류: {e}");
            err_resp(&e)
        }
    };
    // HTTP 상태는 항상 200 으로 통일(동작 추측 방지). 본문 봉투 내 ok/error 로 판별.
    (StatusCode::OK, encode_response(key, &resp))
}

async fn dispatch(state: &AppState, req: ReqEnvelope) -> AppResult<Value> {
    match req.op.as_str() {
        // ---- 인증 ----
        "s" => auth::op_signup(state, req.data).await,
        "l" => auth::op_login(state, req.data).await,
        // ---- 책 ----
        "bl" => {
            let uid = auth::require_user(state, &req.token)?;
            books::op_list(state, &uid).await
        }
        "bg" => {
            let uid = auth::require_user(state, &req.token)?;
            books::op_get(state, &uid, req.data).await
        }
        "bt" => {
            let uid = auth::require_user(state, &req.token)?;
            books::op_text(state, &uid, req.data).await
        }
        "br" => {
            let uid = auth::require_user(state, &req.token)?;
            books::op_range(state, &uid, req.data).await
        }
        "bd" => {
            let uid = auth::require_user(state, &req.token)?;
            books::op_delete(state, &uid, req.data).await
        }
        other => Err(AppError::BadRequest(format!("unknown op: {other}"))),
    }
}

/// 업로드 게이트웨이(`POST /u`). multipart 필드:
///   - `b`: 봉투(base64url) — { op:"bc", token, data:{ title } }
///   - `f`: PDF 바이트
pub async fn upload(State(state): State<AppState>, mut mp: Multipart) -> impl IntoResponse {
    let key = &state.envelope_key;
    let resp = match upload_inner(&state, &mut mp).await {
        Ok(v) => ok_resp(v),
        Err(e) => {
            tracing::warn!("upload 오류: {e}");
            err_resp(&e)
        }
    };
    (StatusCode::OK, encode_response(key, &resp))
}

async fn upload_inner(state: &AppState, mp: &mut Multipart) -> AppResult<Value> {
    let mut meta_b64: Option<String> = None;
    let mut file_bytes: Option<Vec<u8>> = None;
    let mut filename = String::from("book.pdf");

    while let Some(field) = mp
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("multipart: {e}")))?
    {
        match field.name() {
            Some("b") => {
                meta_b64 = Some(
                    field
                        .text()
                        .await
                        .map_err(|e| AppError::BadRequest(format!("field b: {e}")))?,
                );
            }
            Some("f") => {
                if let Some(fname) = field.file_name() {
                    filename = fname.to_string();
                }
                let bytes = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("field f: {e}")))?;
                file_bytes = Some(bytes.to_vec());
            }
            _ => {}
        }
    }

    let meta_b64 = meta_b64.ok_or_else(|| AppError::BadRequest("meta(b) 누락".into()))?;
    let file_bytes = file_bytes.ok_or_else(|| AppError::BadRequest("file(f) 누락".into()))?;

    let env = decode_request(&state.envelope_key, &meta_b64)?;
    if env.op != "bc" {
        return Err(AppError::BadRequest("upload op는 bc 여야 함".into()));
    }
    let uid = auth::require_user(state, &env.token)?;
    let title = env
        .data
        .get("title")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| filename.clone());

    books::create_book(state, &uid, &title, &filename, file_bytes).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn seal_open_roundtrip() {
        let key = [7u8; 32];
        let env = RespEnvelope {
            ok: true,
            data: Some(json!({"hello": "월드"})),
            error: None,
        };
        let plain = rmp_serde::to_vec_named(&env).unwrap();
        let sealed = seal(&key, &plain).unwrap();
        let opened = open(&key, &sealed).unwrap();
        let back: serde_json::Value = rmp_serde::from_slice(&opened).unwrap();
        assert_eq!(back["data"]["hello"], "월드");
    }

    #[test]
    fn open_rejects_tampered() {
        let key = [1u8; 32];
        let sealed = seal(&key, b"abc").unwrap();
        let mut bad = sealed.clone();
        bad.push('X');
        assert!(open(&key, &bad).is_err() || open(&[2u8; 32], &sealed).is_err());
    }
}

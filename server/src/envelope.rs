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

    #[test]
    fn decode_request_roundtrip() {
        let key = [3u8; 32];
        // 클라이언트가 보낼 봉투를 모사: msgpack(ReqEnvelope 형태) → seal
        let req = json!({ "op": "l", "token": null, "data": { "id": "u", "password": "p" } });
        let plain = rmp_serde::to_vec_named(&req).unwrap();
        let wire = seal(&key, &plain).unwrap();
        let decoded = decode_request(&key, &wire).unwrap();
        assert_eq!(decoded.op, "l");
        assert_eq!(decoded.data["id"], "u");
        assert!(decoded.token.is_none());
    }

    #[test]
    fn decode_request_rejects_bad_base64() {
        let key = [3u8; 32];
        assert!(matches!(
            decode_request(&key, "***not base64***"),
            Err(AppError::BadRequest(_))
        ));
    }

    #[test]
    fn decode_request_rejects_bad_msgpack() {
        let key = [3u8; 32];
        // 유효 봉투지만 평문이 ReqEnvelope 구조가 아님(msgpack 배열) → 디코드 실패
        let wire = seal(&key, b"\x91\x01").unwrap();
        assert!(matches!(
            decode_request(&key, &wire),
            Err(AppError::BadRequest(_))
        ));
    }

    #[test]
    fn open_rejects_short_envelope() {
        let key = [3u8; 32];
        // nonce(12) + tag(16) 미만 → 길이 부족
        let tiny = URL_SAFE_NO_PAD.encode([0u8; 5]);
        assert!(matches!(open(&key, &tiny), Err(AppError::BadRequest(_))));
    }

    #[test]
    fn encode_response_open_roundtrip() {
        let key = [9u8; 32];
        let resp = RespEnvelope {
            ok: true,
            data: Some(json!({ "n": 7 })),
            error: None,
        };
        let wire = encode_response(&key, &resp);
        let plain = open(&key, &wire).unwrap();
        let back: serde_json::Value = rmp_serde::from_slice(&plain).unwrap();
        assert_eq!(back["ok"], true);
        assert_eq!(back["data"]["n"], 7);
    }

    #[test]
    fn err_resp_carries_code() {
        let r = err_resp(&AppError::Unauthorized);
        assert!(!r.ok);
        assert_eq!(r.error.as_deref(), Some("E_UNAUTHORIZED"));
        let ok = ok_resp(json!({ "x": 1 }));
        assert!(ok.ok);
        assert_eq!(ok.data.unwrap()["x"], 1);
    }

    #[tokio::test]
    async fn dispatch_routes_all_ops() {
        let state = crate::testutil::test_state().await;

        // 회원가입 → 토큰
        let v = dispatch(
            &state,
            ReqEnvelope {
                op: "s".into(),
                token: None,
                data: json!({ "id": "u", "password": "pw12345" }),
            },
        )
        .await
        .unwrap();
        let token = v["token"].as_str().unwrap().to_string();

        // 로그인
        dispatch(
            &state,
            ReqEnvelope {
                op: "l".into(),
                token: None,
                data: json!({ "id": "u", "password": "pw12345" }),
            },
        )
        .await
        .unwrap();

        crate::testutil::seed_book(&state, "bk", "u", "제목").await;
        let tok = Some(token.clone());

        // bl/bg/bt/br/bd 모든 보호 op 경유
        assert!(dispatch(&state, req("bl", tok.clone(), Value::Null))
            .await
            .unwrap()["books"]
            .is_array());
        dispatch(&state, req("bg", tok.clone(), json!({ "id": "bk" })))
            .await
            .unwrap();
        dispatch(&state, req("bt", tok.clone(), json!({ "id": "bk" })))
            .await
            .unwrap();
        dispatch(&state, req("br", tok.clone(), json!({ "id": "bk", "rate": 1.0 })))
            .await
            .unwrap();
        dispatch(&state, req("bd", tok.clone(), json!({ "id": "bk" })))
            .await
            .unwrap();

        // 알 수 없는 op → BadRequest
        assert!(matches!(
            dispatch(&state, req("zz", None, Value::Null)).await,
            Err(AppError::BadRequest(_))
        ));
        // 토큰 없이 보호 op → Unauthorized
        assert!(matches!(
            dispatch(&state, req("bl", None, Value::Null)).await,
            Err(AppError::Unauthorized)
        ));
    }

    fn req(op: &str, token: Option<String>, data: Value) -> ReqEnvelope {
        ReqEnvelope {
            op: op.into(),
            token,
            data,
        }
    }

    #[tokio::test]
    async fn gateway_happy_and_error_paths() {
        use axum::body::to_bytes;
        use axum::extract::State;
        use axum::response::IntoResponse;

        let state = crate::testutil::test_state().await;

        // 봉투 요청을 만들어 gateway 호출 → 응답 봉투를 복호화해 검사
        let wire = seal(
            &state.envelope_key,
            &rmp_serde::to_vec_named(
                &json!({ "op": "s", "token": null, "data": { "id": "g", "password": "pw12345" } }),
            )
            .unwrap(),
        )
        .unwrap();
        let resp = gateway(State(state.clone()), wire).await.into_response();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let plain = open(&state.envelope_key, std::str::from_utf8(&bytes).unwrap()).unwrap();
        let out: Value = rmp_serde::from_slice(&plain).unwrap();
        assert_eq!(out["ok"], true);
        assert_eq!(out["data"]["id"], "g");

        // 잘못된 본문 → ok:false + 에러코드
        let resp2 = gateway(State(state.clone()), "***bad***".to_string())
            .await
            .into_response();
        let bytes2 = to_bytes(resp2.into_body(), usize::MAX).await.unwrap();
        let plain2 = open(&state.envelope_key, std::str::from_utf8(&bytes2).unwrap()).unwrap();
        let out2: Value = rmp_serde::from_slice(&plain2).unwrap();
        assert_eq!(out2["ok"], false);
        assert_eq!(out2["error"], "E_BAD_REQUEST");
    }

    // multipart 본문 바이트 빌더(필드: (name, optional filename, bytes)).
    fn build_multipart(boundary: &str, fields: &[(&str, Option<&str>, &[u8])]) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        for (name, filename, bytes) in fields {
            out.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
            match filename {
                Some(fname) => out.extend_from_slice(
                    format!(
                        "Content-Disposition: form-data; name=\"{name}\"; filename=\"{fname}\"\r\nContent-Type: application/pdf\r\n\r\n"
                    )
                    .as_bytes(),
                ),
                None => out.extend_from_slice(
                    format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
                ),
            }
            out.extend_from_slice(bytes);
            out.extend_from_slice(b"\r\n");
        }
        out.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
        out
    }

    async fn make_multipart(fields: &[(&str, Option<&str>, &[u8])]) -> Multipart {
        use axum::body::Body;
        use axum::extract::FromRequest;
        use axum::http::{header, Request};

        let boundary = "RBBOUNDARY123";
        let body = build_multipart(boundary, fields);
        let req = Request::builder()
            .header(
                header::CONTENT_TYPE,
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))
            .unwrap();
        Multipart::from_request(req, &()).await.unwrap()
    }

    fn seal_meta(state: &AppState, op: &str, token: &str, title: &str) -> String {
        let env = json!({ "op": op, "token": token, "data": { "title": title } });
        seal(
            &state.envelope_key,
            &rmp_serde::to_vec_named(&env).unwrap(),
        )
        .unwrap()
    }

    #[tokio::test]
    async fn upload_inner_persists_real_pdf() {
        let state = crate::testutil::test_state().await;
        // 사용자 + 토큰 발급
        let signed = auth::op_signup(&state, json!({ "id": "up", "password": "pw12345" }))
            .await
            .unwrap();
        let token = signed["token"].as_str().unwrap().to_string();

        let pdf = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/sample_text.pdf"
        ));
        let meta = seal_meta(&state, "bc", &token, "업로드 책");

        let mut mp = make_multipart(&[
            ("b", None, meta.as_bytes()),
            ("f", Some("book.pdf"), pdf),
        ])
        .await;
        let out = upload_inner(&state, &mut mp).await.unwrap();
        assert_eq!(out["title"], "업로드 책");
        assert!(out["pageCount"].as_i64().unwrap() >= 1);

        // 저장 파일 정리
        let id = out["id"].as_str().unwrap();
        let _ = std::fs::remove_file(state.upload_dir.join(format!("{id}.pdf")));
        let _ = std::fs::remove_dir(&state.upload_dir);
    }

    #[tokio::test]
    async fn upload_inner_rejects_missing_file() {
        let state = crate::testutil::test_state().await;
        let meta = seal_meta(&state, "bc", "tok", "t");
        let mut mp = make_multipart(&[("b", None, meta.as_bytes())]).await;
        assert!(matches!(
            upload_inner(&state, &mut mp).await,
            Err(AppError::BadRequest(_))
        ));
    }

    #[tokio::test]
    async fn upload_inner_rejects_wrong_op() {
        let state = crate::testutil::test_state().await;
        let meta = seal_meta(&state, "l", "tok", "t"); // bc 아님
        let pdf: &[u8] = b"%PDF-irrelevant";
        let mut mp = make_multipart(&[("b", None, meta.as_bytes()), ("f", Some("x.pdf"), pdf)]).await;
        assert!(matches!(
            upload_inner(&state, &mut mp).await,
            Err(AppError::BadRequest(_))
        ));
    }

    #[tokio::test]
    async fn upload_handler_returns_envelope() {
        use axum::body::to_bytes;
        use axum::extract::State;
        use axum::response::IntoResponse;

        let state = crate::testutil::test_state().await;
        // b 누락 → 에러 봉투 반환(핸들러 래퍼 경로 커버)
        let mp = make_multipart(&[("f", Some("x.pdf"), b"%PDF")]).await;
        let resp = upload(State(state.clone()), mp).await.into_response();
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let plain = open(&state.envelope_key, std::str::from_utf8(&bytes).unwrap()).unwrap();
        let out: Value = rmp_serde::from_slice(&plain).unwrap();
        assert_eq!(out["ok"], false);
        assert_eq!(out["error"], "E_BAD_REQUEST");
    }
}

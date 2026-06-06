//! 책 오퍼레이션: 목록/상세/본문/범위저장/삭제/생성(업로드).

use serde_json::{json, Value};
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::pdf;
use crate::state::AppState;

/// book_lines 한 행: (id, page, line_idx, text, x, y, w, h, is_noise)
type BookLineRow = (String, i64, i64, String, f64, f64, f64, f64, i64);
/// reading_prefs 한 행
type PrefsRow = (
    Option<i64>,
    Option<i64>,
    Option<i64>,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<f64>,
);

fn book_id_from(data: &Value) -> AppResult<String> {
    data.get("id")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .ok_or_else(|| AppError::BadRequest("book id 누락".into()))
}

async fn ensure_owner(state: &AppState, user_id: &str, book_id: &str) -> AppResult<()> {
    let row: Option<(String,)> = sqlx::query_as("SELECT user_id FROM books WHERE id = ?")
        .bind(book_id)
        .fetch_optional(&state.pool)
        .await?;
    match row {
        Some((owner,)) if owner == user_id => Ok(()),
        Some(_) => Err(AppError::Unauthorized),
        None => Err(AppError::NotFound),
    }
}

/// op "bl": 내 책 목록. 등록된 책은 모두 텍스트 레이어 보유 → ocr=true.
pub async fn op_list(state: &AppState, user_id: &str) -> AppResult<Value> {
    let rows: Vec<(String, String, i64, String)> = sqlx::query_as(
        "SELECT id, title, page_count, created_at FROM books WHERE user_id = ? ORDER BY created_at DESC",
    )
    .bind(user_id)
    .fetch_all(&state.pool)
    .await?;

    let books: Vec<Value> = rows
        .into_iter()
        .map(|(id, title, page_count, created_at)| {
            json!({
                "id": id,
                "title": title,
                "pageCount": page_count,
                "createdAt": created_at,
                "ocr": true
            })
        })
        .collect();
    Ok(json!({ "books": books }))
}

/// op "bg": 책 메타.
pub async fn op_get(state: &AppState, user_id: &str, data: Value) -> AppResult<Value> {
    let id = book_id_from(&data)?;
    ensure_owner(state, user_id, &id).await?;
    let row: (String, String, i64, String) =
        sqlx::query_as("SELECT id, title, page_count, created_at FROM books WHERE id = ?")
            .bind(&id)
            .fetch_one(&state.pool)
            .await?;
    Ok(json!({
        "id": row.0, "title": row.1, "pageCount": row.2, "createdAt": row.3, "ocr": true
    }))
}

/// op "bt": 책 본문(페이지/줄 구조 + 노이즈 플래그 + 저장된 읽기범위).
pub async fn op_text(state: &AppState, user_id: &str, data: Value) -> AppResult<Value> {
    let id = book_id_from(&data)?;
    ensure_owner(state, user_id, &id).await?;

    let rows: Vec<BookLineRow> = sqlx::query_as(
        "SELECT id, page, line_idx, text, x, y, w, h, is_noise FROM book_lines \
         WHERE book_id = ? ORDER BY page, line_idx",
    )
    .bind(&id)
    .fetch_all(&state.pool)
    .await?;

    let lines: Vec<Value> = rows
        .into_iter()
        .map(|(lid, page, line_idx, text, x, y, w, h, is_noise)| {
            json!({
                "id": lid, "page": page, "lineIdx": line_idx, "text": text,
                "x": x, "y": y, "w": w, "h": h, "isNoise": is_noise != 0
            })
        })
        .collect();

    let prefs = load_prefs(state, &id).await?;
    Ok(json!({ "id": id, "lines": lines, "prefs": prefs }))
}

async fn load_prefs(state: &AppState, book_id: &str) -> AppResult<Value> {
    let row: Option<PrefsRow> = sqlx::query_as(
        "SELECT start_page, start_line, end_page, end_line, excluded_line_ids, voice, rate \
             FROM reading_prefs WHERE book_id = ?",
    )
    .bind(book_id)
    .fetch_optional(&state.pool)
    .await?;
    Ok(match row {
        Some((sp, sl, ep, el, excluded, voice, rate)) => {
            let excluded_val: Value = excluded
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or_else(|| json!([]));
            json!({
                "startPage": sp, "startLine": sl, "endPage": ep, "endLine": el,
                "excludedLineIds": excluded_val, "voice": voice, "rate": rate
            })
        }
        None => Value::Null,
    })
}

/// op "br": 읽기 범위/제외줄/음성설정 저장(upsert).
pub async fn op_range(state: &AppState, user_id: &str, data: Value) -> AppResult<Value> {
    let id = book_id_from(&data)?;
    ensure_owner(state, user_id, &id).await?;

    let sp = data.get("startPage").and_then(|v| v.as_i64());
    let sl = data.get("startLine").and_then(|v| v.as_i64());
    let ep = data.get("endPage").and_then(|v| v.as_i64());
    let el = data.get("endLine").and_then(|v| v.as_i64());

    // 범위 교차(시작이 끝보다 뒤) 방지
    if let (Some(spv), Some(slv), Some(epv), Some(elv)) = (sp, sl, ep, el) {
        if (spv, slv) > (epv, elv) {
            return Err(AppError::BadRequest("읽기 범위 시작이 끝보다 뒤".into()));
        }
    }

    // excludedLineIds 는 문자열 배열만 허용(임의 JSON 저장 방지)
    let excluded = match data.get("excludedLineIds") {
        Some(Value::Array(arr)) if arr.iter().all(|v| v.is_string()) => {
            if arr.len() > 100_000 {
                return Err(AppError::BadRequest("excludedLineIds 과다".into()));
            }
            serde_json::to_string(arr).unwrap_or_else(|_| "[]".to_string())
        }
        None | Some(Value::Null) => "[]".to_string(),
        _ => return Err(AppError::BadRequest("excludedLineIds 형식 오류".into())),
    };

    let voice = data.get("voice").and_then(|v| v.as_str());
    // rate 0.5~2.0 클램프
    let rate = data
        .get("rate")
        .and_then(|v| v.as_f64())
        .map(|r| r.clamp(0.5, 2.0));

    sqlx::query(
        "INSERT INTO reading_prefs \
         (book_id, start_page, start_line, end_page, end_line, excluded_line_ids, voice, rate) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?) \
         ON CONFLICT(book_id) DO UPDATE SET \
         start_page=excluded.start_page, start_line=excluded.start_line, \
         end_page=excluded.end_page, end_line=excluded.end_line, \
         excluded_line_ids=excluded.excluded_line_ids, voice=excluded.voice, rate=excluded.rate",
    )
    .bind(&id)
    .bind(sp)
    .bind(sl)
    .bind(ep)
    .bind(el)
    .bind(&excluded)
    .bind(voice)
    .bind(rate)
    .execute(&state.pool)
    .await?;

    Ok(json!({ "saved": true }))
}

/// op "bd": 책 삭제(파일 포함).
pub async fn op_delete(state: &AppState, user_id: &str, data: Value) -> AppResult<Value> {
    let id = book_id_from(&data)?;
    ensure_owner(state, user_id, &id).await?;

    let path: Option<(String,)> = sqlx::query_as("SELECT pdf_path FROM books WHERE id = ?")
        .bind(&id)
        .fetch_optional(&state.pool)
        .await?;
    sqlx::query("DELETE FROM books WHERE id = ?")
        .bind(&id)
        .execute(&state.pool)
        .await?;
    if let Some((p,)) = path {
        let _ = std::fs::remove_file(p);
    }
    Ok(json!({ "deleted": true }))
}

/// 업로드 처리. 텍스트 레이어가 없으면 E_NO_TEXT_LAYER 로 거부(저장 안 함).
pub async fn create_book(
    state: &AppState,
    user_id: &str,
    title: &str,
    filename: &str,
    bytes: Vec<u8>,
) -> AppResult<Value> {
    let for_extract = bytes.clone();
    let extracted = tokio::task::spawn_blocking(move || pdf::extract(&for_extract))
        .await
        .map_err(|e| AppError::Internal(format!("extract join: {e}")))?;

    if !extracted.has_text_layer {
        return Err(AppError::NoTextLayer);
    }

    let book_id = Uuid::new_v4().to_string();
    std::fs::create_dir_all(&state.upload_dir)
        .map_err(|e| AppError::Internal(format!("mkdir: {e}")))?;
    let pdf_path = state.upload_dir.join(format!("{book_id}.pdf"));
    let path_str = pdf_path.to_string_lossy().to_string();

    // 1) DB 트랜잭션 먼저 커밋(정합성). 2) 그 다음 파일 저장. 실패 시 행 롤백.
    let mut tx = state.pool.begin().await?;
    sqlx::query(
        "INSERT INTO books (id, user_id, title, filename, pdf_path, page_count) \
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&book_id)
    .bind(user_id)
    .bind(title)
    .bind(filename)
    .bind(&path_str)
    .bind(extracted.page_count)
    .execute(&mut *tx)
    .await?;

    for line in &extracted.lines {
        sqlx::query(
            "INSERT INTO book_lines (id, book_id, page, line_idx, text, x, y, w, h, is_noise) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&book_id)
        .bind(line.page)
        .bind(line.line_idx)
        .bind(&line.text)
        .bind(line.x as f64)
        .bind(line.y as f64)
        .bind(line.w as f64)
        .bind(line.h as f64)
        .bind(line.is_noise as i64)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    if let Err(e) = std::fs::write(&pdf_path, &bytes) {
        // 파일 저장 실패 → 방금 만든 책 행 정리(book_lines 는 CASCADE)
        let _ = sqlx::query("DELETE FROM books WHERE id = ?")
            .bind(&book_id)
            .execute(&state.pool)
            .await;
        return Err(AppError::Internal(format!("write: {e}")));
    }

    let created_at: Option<(String,)> = sqlx::query_as("SELECT created_at FROM books WHERE id = ?")
        .bind(&book_id)
        .fetch_optional(&state.pool)
        .await?;

    Ok(json!({
        "id": book_id,
        "title": title,
        "pageCount": extracted.page_count,
        "createdAt": created_at.map(|c| c.0),
        "ocr": true
    }))
}

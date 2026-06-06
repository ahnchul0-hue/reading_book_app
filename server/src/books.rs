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

    persist_book(state, user_id, title, filename, &extracted, &bytes).await
}

/// 추출 결과를 DB(트랜잭션)와 파일로 저장한다. PDF 파싱과 분리해 단위 테스트 가능.
async fn persist_book(
    state: &AppState,
    user_id: &str,
    title: &str,
    filename: &str,
    extracted: &pdf::ExtractResult,
    bytes: &[u8],
) -> AppResult<Value> {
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

    if let Err(e) = std::fs::write(&pdf_path, bytes) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{seed_book, seed_user, test_state};

    async fn setup() -> (AppState, String) {
        let state = test_state().await;
        seed_user(&state, "owner", "pw").await;
        seed_book(&state, "book1", "owner", "제목").await;
        (state, "owner".to_string())
    }

    fn extracted_line(page: i64, idx: i64, text: &str) -> pdf::ExtractedLine {
        pdf::ExtractedLine {
            page,
            line_idx: idx,
            text: text.to_string(),
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
            is_noise: false,
        }
    }

    #[test]
    fn book_id_from_validation() {
        assert_eq!(book_id_from(&json!({ "id": "x" })).unwrap(), "x");
        assert!(matches!(
            book_id_from(&json!({})),
            Err(AppError::BadRequest(_))
        ));
        assert!(matches!(
            book_id_from(&json!({ "id": "" })),
            Err(AppError::BadRequest(_))
        ));
    }

    #[tokio::test]
    async fn ensure_owner_paths() {
        let (state, uid) = setup().await;
        ensure_owner(&state, &uid, "book1").await.unwrap();
        seed_user(&state, "intruder", "pw").await;
        assert!(matches!(
            ensure_owner(&state, "intruder", "book1").await,
            Err(AppError::Unauthorized)
        ));
        assert!(matches!(
            ensure_owner(&state, &uid, "ghost").await,
            Err(AppError::NotFound)
        ));
    }

    #[tokio::test]
    async fn list_and_get_return_seeded() {
        let (state, uid) = setup().await;
        let list = op_list(&state, &uid).await.unwrap();
        let books = list["books"].as_array().unwrap();
        assert_eq!(books.len(), 1);
        assert_eq!(books[0]["id"], "book1");
        assert_eq!(books[0]["ocr"], true);

        let g = op_get(&state, &uid, json!({ "id": "book1" }))
            .await
            .unwrap();
        assert_eq!(g["title"], "제목");
        assert_eq!(g["pageCount"], 3);
    }

    #[tokio::test]
    async fn text_returns_lines_and_null_prefs() {
        let (state, uid) = setup().await;
        for (i, t) in ["첫 줄", "둘째 줄"].iter().enumerate() {
            sqlx::query(
                "INSERT INTO book_lines (id, book_id, page, line_idx, text) VALUES (?, ?, ?, ?, ?)",
            )
            .bind(format!("l{i}"))
            .bind("book1")
            .bind(1i64)
            .bind(i as i64)
            .bind(*t)
            .execute(&state.pool)
            .await
            .unwrap();
        }
        let out = op_text(&state, &uid, json!({ "id": "book1" }))
            .await
            .unwrap();
        assert_eq!(out["lines"].as_array().unwrap().len(), 2);
        assert_eq!(out["lines"][0]["isNoise"], false);
        assert_eq!(out["prefs"], Value::Null); // 저장 전이라 null
    }

    #[tokio::test]
    async fn range_rejects_inverted() {
        let (state, uid) = setup().await;
        let err = op_range(
            &state,
            &uid,
            json!({ "id": "book1", "startPage": 5, "startLine": 0, "endPage": 2, "endLine": 0 }),
        )
        .await;
        assert!(matches!(err, Err(AppError::BadRequest(_))));
    }

    #[tokio::test]
    async fn range_rejects_bad_excluded() {
        let (state, uid) = setup().await;
        // 비문자열 배열
        assert!(matches!(
            op_range(
                &state,
                &uid,
                json!({ "id": "book1", "excludedLineIds": [1, 2, 3] })
            )
            .await,
            Err(AppError::BadRequest(_))
        ));
        // 배열이 아님
        assert!(matches!(
            op_range(
                &state,
                &uid,
                json!({ "id": "book1", "excludedLineIds": "nope" })
            )
            .await,
            Err(AppError::BadRequest(_))
        ));
    }

    #[tokio::test]
    async fn range_clamps_rate_and_upserts() {
        let (state, uid) = setup().await;
        // rate 3.0 → 2.0 클램프 + excluded 저장
        op_range(
            &state,
            &uid,
            json!({ "id": "book1", "rate": 3.0, "excludedLineIds": ["a", "b"] }),
        )
        .await
        .unwrap();
        let prefs = load_prefs(&state, "book1").await.unwrap();
        assert_eq!(prefs["rate"], 2.0);
        assert_eq!(prefs["excludedLineIds"], json!(["a", "b"]));

        // 재호출 → upsert (rate 0.1 → 0.5)
        op_range(&state, &uid, json!({ "id": "book1", "rate": 0.1 }))
            .await
            .unwrap();
        let prefs2 = load_prefs(&state, "book1").await.unwrap();
        assert_eq!(prefs2["rate"], 0.5);

        let cnt: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM reading_prefs WHERE book_id = ?")
            .bind("book1")
            .fetch_one(&state.pool)
            .await
            .unwrap();
        assert_eq!(cnt.0, 1); // upsert 로 단일 행 유지
    }

    #[tokio::test]
    async fn range_accepts_valid_and_null_excluded() {
        let (state, uid) = setup().await;
        op_range(
            &state,
            &uid,
            json!({ "id": "book1", "startPage": 1, "startLine": 0, "endPage": 3, "endLine": 5, "excludedLineIds": null }),
        )
        .await
        .unwrap();
        let prefs = load_prefs(&state, "book1").await.unwrap();
        assert_eq!(prefs["excludedLineIds"], json!([]));
        assert_eq!(prefs["startPage"], 1);
    }

    #[tokio::test]
    async fn delete_removes_and_guards_owner() {
        let (state, uid) = setup().await;
        seed_user(&state, "other", "pw").await;
        // 타인은 삭제 불가
        assert!(matches!(
            op_delete(&state, "other", json!({ "id": "book1" })).await,
            Err(AppError::Unauthorized)
        ));
        // 소유자 삭제 성공
        let out = op_delete(&state, &uid, json!({ "id": "book1" }))
            .await
            .unwrap();
        assert_eq!(out["deleted"], true);
        // 삭제 후 조회 → NotFound
        assert!(matches!(
            op_get(&state, &uid, json!({ "id": "book1" })).await,
            Err(AppError::NotFound)
        ));
    }

    #[tokio::test]
    async fn create_book_rejects_no_text_layer() {
        let (state, uid) = setup().await;
        // PDF 가 아닌 바이트 → 텍스트 레이어 없음 → 거부
        let err = create_book(&state, &uid, "x", "x.pdf", b"not a pdf".to_vec()).await;
        assert!(matches!(err, Err(AppError::NoTextLayer)));
    }

    #[tokio::test]
    async fn persist_book_inserts_rows_and_file() {
        let (state, uid) = setup().await;
        let extracted = pdf::ExtractResult {
            page_count: 2,
            has_text_layer: true,
            lines: vec![
                extracted_line(1, 0, "본문 한 줄"),
                extracted_line(1, 1, "또 한 줄"),
            ],
        };
        let out = persist_book(&state, &uid, "새 책", "new.pdf", &extracted, b"%PDF fake")
            .await
            .unwrap();
        assert_eq!(out["title"], "새 책");
        assert_eq!(out["pageCount"], 2);
        let id = out["id"].as_str().unwrap().to_string();

        let cnt: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM book_lines WHERE book_id = ?")
            .bind(&id)
            .fetch_one(&state.pool)
            .await
            .unwrap();
        assert_eq!(cnt.0, 2);

        let path = state.upload_dir.join(format!("{id}.pdf"));
        assert!(path.exists());
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&state.upload_dir);
    }
}

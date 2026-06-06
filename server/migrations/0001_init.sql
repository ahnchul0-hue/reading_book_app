-- 초기 스키마. 등록된 book 은 정의상 모두 텍스트 레이어(OCR) 보유.
CREATE TABLE IF NOT EXISTS users (
    id            TEXT PRIMARY KEY,
    password_hash TEXT NOT NULL,
    created_at    TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS books (
    id         TEXT PRIMARY KEY,
    user_id    TEXT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    title      TEXT NOT NULL,
    filename   TEXT NOT NULL,
    pdf_path   TEXT NOT NULL,
    page_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS book_lines (
    id        TEXT PRIMARY KEY,
    book_id   TEXT NOT NULL REFERENCES books (id) ON DELETE CASCADE,
    page      INTEGER NOT NULL,
    line_idx  INTEGER NOT NULL,
    text      TEXT NOT NULL,
    x         REAL NOT NULL DEFAULT 0,
    y         REAL NOT NULL DEFAULT 0,
    w         REAL NOT NULL DEFAULT 0,
    h         REAL NOT NULL DEFAULT 0,
    is_noise  INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_book_lines_book ON book_lines (book_id, page, line_idx);

CREATE TABLE IF NOT EXISTS reading_prefs (
    book_id           TEXT PRIMARY KEY REFERENCES books (id) ON DELETE CASCADE,
    start_page        INTEGER,
    start_line        INTEGER,
    end_page          INTEGER,
    end_line          INTEGER,
    excluded_line_ids TEXT,
    voice             TEXT,
    rate              REAL
);

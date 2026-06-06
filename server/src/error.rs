//! 애플리케이션 에러. 봉투(envelope) 응답으로 변환되며, 코드 문자열로 클라이언트에 전달된다.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("E_BAD_REQUEST")]
    BadRequest(String),
    #[error("E_UNAUTHORIZED")]
    Unauthorized,
    #[error("E_NOT_FOUND")]
    NotFound,
    #[error("E_CONFLICT")]
    Conflict(String),
    /// PDF 에 텍스트 레이어(OCR)가 없음 → 등록 거부
    #[error("E_NO_TEXT_LAYER")]
    NoTextLayer,
    #[error("E_INTERNAL")]
    Internal(String),
}

impl AppError {
    /// 클라이언트에 전달할 에러 코드 문자열.
    pub fn code(&self) -> &'static str {
        match self {
            AppError::BadRequest(_) => "E_BAD_REQUEST",
            AppError::Unauthorized => "E_UNAUTHORIZED",
            AppError::NotFound => "E_NOT_FOUND",
            AppError::Conflict(_) => "E_CONFLICT",
            AppError::NoTextLayer => "E_NO_TEXT_LAYER",
            AppError::Internal(_) => "E_INTERNAL",
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        match e {
            sqlx::Error::RowNotFound => AppError::NotFound,
            other => AppError::Internal(other.to_string()),
        }
    }
}

impl From<anyhow::Error> for AppError {
    fn from(e: anyhow::Error) -> Self {
        AppError::Internal(e.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;

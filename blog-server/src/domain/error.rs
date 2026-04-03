use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use serde::Serialize;
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("user not found: {0}")]
    UserNotFound(i64),
    #[error("user already exist")]
    UserAlreadyExist,
    #[error("internal server error: {0}")]
    Internal(String),
    #[error("invalid credentionals")]
    InvalidCredentionals,
    #[error("Post not found: {0}")]
    PostNotFound(i64),
    #[error("forbidden")]
    Forbidden,
    #[error("validation error: {0}")]
    Validation(String),
}

#[derive(Debug, Error)]
pub enum BlogError {
    #[error("unauthorized")]
    Unauthorized,
    #[error("validation error: {0}")]
    Validation(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("internal server error: {0}")]
    Internal(String),
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    error: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    details: Option<serde_json::Value>,
}

impl ResponseError for BlogError {
    fn status_code(&self) -> actix_web::http::StatusCode {
        match self {
            BlogError::Validation(_) => StatusCode::BAD_REQUEST,
            BlogError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
            BlogError::NotFound(_) => StatusCode::NOT_FOUND,
            BlogError::Unauthorized => StatusCode::UNAUTHORIZED,
        }
    }

    fn error_response(&self) -> HttpResponse {
        let message = self.to_string();
        let details = match self {
            BlogError::Validation(msg) => Some(json!({"message": msg})),
            BlogError::NotFound(resourse) => Some(json!({ "resourse": resourse })),
            BlogError::Unauthorized => None,
            BlogError::Internal(_) => None,
        };
        let body = ErrorBody {
            error: &message,
            details,
        };
        HttpResponse::build(self.status_code()).json(body)
    }
}

impl From<DomainError> for BlogError {
    fn from(error: DomainError) -> Self {
        match error {
            DomainError::UserNotFound(id) => BlogError::NotFound(format!("User not found: {}", id)),
            DomainError::Forbidden => BlogError::Validation(format!("Forbidden")),
            DomainError::Internal(msg) => BlogError::Internal(msg),
            DomainError::InvalidCredentionals => {
                BlogError::Validation(format!("Wrong username/pass"))
            }
            DomainError::PostNotFound(id) => BlogError::NotFound(format!("Post not found: {id}")),
            DomainError::UserAlreadyExist => BlogError::Validation(format!("User exist")),
            DomainError::Validation(msg) => BlogError::Validation(msg),
        }
    }
}

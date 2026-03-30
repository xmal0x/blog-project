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
}

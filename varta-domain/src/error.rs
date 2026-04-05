use thiserror::Error;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("internal error: {0}")]
    Internal(String),
    #[error("validation error: {0}")]
    Validation(String),
}

pub type DomainResult<T> = Result<T, DomainError>;

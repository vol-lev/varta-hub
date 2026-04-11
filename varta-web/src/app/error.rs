use thiserror::Error;
use varta_domain::error::DomainError;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Domain(#[from] DomainError),
    #[error("state error: {0}")]
    State(#[from] crate::app::state_keeper::StateError),
    #[error("config error: {0}")]
    Config(#[from] config::ConfigError),
    #[error("internal error: {0}")]
    Internal(#[from] anyhow::Error),
    #[error("validation error: {0}")]
    Validation(String),
}

pub type AppResult<T> = Result<T, AppError>;

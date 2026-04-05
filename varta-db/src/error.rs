use thiserror::Error;
use varta_domain::error::DomainError;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("database error: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("migration error: {0}")]
    Migration(String),
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

impl From<DbError> for DomainError {
    fn from(e: DbError) -> Self {
        DomainError::Database(Box::new(e))
    }
}

pub(crate) fn map_db_err(entity: &'static str, err: sqlx::Error) -> DomainError {
    if let sqlx::Error::Database(ref db_err) = err {
        if db_err.is_unique_violation() {
            return DomainError::Duplicate {
                entity,
                id: db_err.message().to_string(),
            };
        }
    }
    DomainError::Database(Box::new(err))
}

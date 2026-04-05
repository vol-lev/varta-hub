use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};

use crate::error::DbError;

pub async fn build_pool(db_path: &str) -> Result<SqlitePool, DbError> {
    SqlitePoolOptions::new()
        .max_connections(5)
        .connect(db_path)
        .await
        .map_err(DbError::from)
}

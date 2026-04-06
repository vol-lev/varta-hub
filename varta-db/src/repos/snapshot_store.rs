use async_trait::async_trait;
use chrono::{DateTime, TimeZone, Utc};
use sqlx::{Row, SqlitePool};

use varta_domain::{
    error::{DomainError, DomainResult},
    models::snapshot::SystemInstant,
    ports::snapshot_store::SnapshotStore,
};

use crate::error::map_db_err;

pub struct SqliteSnapshotStore {
    pool: SqlitePool,
}

impl SqliteSnapshotStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

fn from_ts(ts: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(ts, 0).single().unwrap_or(DateTime::UNIX_EPOCH)
}

#[async_trait]
impl SnapshotStore for SqliteSnapshotStore {
    async fn load(&self) -> DomainResult<SystemInstant> {
        let row = sqlx::query(
            "SELECT tick_ts, data FROM snap_instants ORDER BY tick_ts DESC LIMIT 1",
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_db_err("SystemInstant", e))?;

        match row {
            None => Ok(SystemInstant::empty()),
            Some(row) => {
                let tick_ts: i64 = row.get("tick_ts");
                let data_str: String = row.get("data");
                let mut instant: SystemInstant = serde_json::from_str(&data_str)
                    .map_err(|e| DomainError::Internal(Box::new(e)))?;
                // tick_ts column is authoritative
                instant.tick_ts = from_ts(tick_ts);
                Ok(instant)
            }
        }
    }

    async fn save(&self, instant: &SystemInstant) -> DomainResult<u64> {
        let tick_ts = instant.tick_ts.timestamp();
        let data =
            serde_json::to_string(instant).map_err(|e| DomainError::Internal(Box::new(e)))?;

        let result =
            sqlx::query("INSERT OR REPLACE INTO snap_instants (tick_ts, data) VALUES (?, ?)")
                .bind(tick_ts)
                .bind(data)
                .execute(&self.pool)
                .await
                .map_err(|e| map_db_err("SystemInstant", e))?;

        Ok(result.rows_affected())
    }
}

use async_trait::async_trait;
use sqlx::SqlitePool;
use varta_domain::error::{DomainError, DomainResult};
use varta_domain::models::snapshot::SystemInstant;
use varta_domain::ports::snapshot_store::SnapshotStore;

use crate::db_rows::{SnapshotRow, from_ts};
use crate::error::map_db_err;

pub struct SqliteSnapshotStore {
    pool: SqlitePool,
}

impl SqliteSnapshotStore {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SnapshotStore for SqliteSnapshotStore {
    async fn load(&self) -> DomainResult<SystemInstant> {
        let row = sqlx::query_as!(
            SnapshotRow,
            r#"SELECT tick_ts AS "tick_ts!", data AS "data!" FROM snap_instants ORDER BY tick_ts DESC LIMIT 1"#
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_db_err("SystemInstant", e))?;

        match row {
            None => Ok(SystemInstant::empty()),
            Some(row) => {
                // Deserialize from JSON; tick_ts in JSON matches DB column (they're written together).
                let mut instant: SystemInstant = serde_json::from_str(&row.data)
                    .map_err(|e| DomainError::Internal(Box::new(e)))?;
                // Ensure tick_ts reflects the authoritative DB value.
                let db_tick_ts = from_ts(row.tick_ts);
                if instant.tick_ts() != db_tick_ts {
                    let readings = instant.readings().clone();
                    instant = SystemInstant::new(db_tick_ts, readings);
                }
                Ok(instant)
            }
        }
    }

    async fn save(&self, instant: &SystemInstant) -> DomainResult<u64> {
        let tick_ts = instant.tick_ts().timestamp();
        let data =
            serde_json::to_string(instant).map_err(|e| DomainError::Internal(Box::new(e)))?;
        let result = sqlx::query!(
            "INSERT OR REPLACE INTO snap_instants (tick_ts, data) VALUES ($tick_ts, $data)",
            tick_ts,
            data
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("SystemInstant", e))?;
        Ok(result.rows_affected())
    }
}

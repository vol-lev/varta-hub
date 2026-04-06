use std::collections::HashMap;

use async_trait::async_trait;
use sqlx::{Row, SqlitePool};

use varta_domain::{
    error::{DomainError, DomainResult},
    models::device::{Device, DeviceId},
    models::device_type::DeviceTypeId,
    models::metadata::{MetaValueId, Metadata},
    ports::device_repository::DeviceRepository,
};

use crate::error::map_db_err;

pub struct SqliteDeviceRepo {
    pool: SqlitePool,
}

impl SqliteDeviceRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

fn row_to_device(row: &sqlx::sqlite::SqliteRow) -> DomainResult<Device> {
    let id: i64 = row.get("id");
    let device_type_id: i64 = row.get("device_type_id");
    let meta_id: i64 = row.get("meta_id");
    let meta_data: String = row.get("meta_data");

    let tags: HashMap<String, String> =
        serde_json::from_str(&meta_data).map_err(|e| DomainError::Internal(Box::new(e)))?;

    Ok(Device {
        id: DeviceId::new(id),
        device_type_id: DeviceTypeId::new(device_type_id),
        metadata: Metadata {
            id: MetaValueId::new(meta_id),
            tags,
        },
    })
}

const SELECT: &str = "
    SELECT d.id, d.device_type_id,
           mv.id AS meta_id, mv.data AS meta_data
    FROM cfg_devices d
    JOIN cfg_meta_values mv ON mv.id = d.device_metavalue_id";

#[async_trait]
impl DeviceRepository for SqliteDeviceRepo {
    async fn get_all(&self) -> DomainResult<Vec<Device>> {
        let rows = sqlx::query(SELECT)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| map_db_err("Device", e))?;
        rows.iter().map(row_to_device).collect()
    }

    async fn get_by_id(&self, id: DeviceId) -> DomainResult<Device> {
        let q = format!("{SELECT} WHERE d.id = ?");
        let row = sqlx::query(&q)
            .bind(id.into_inner())
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| map_db_err("Device", e))?
            .ok_or_else(|| DomainError::NotFound {
                entity: "Device",
                id: id.into_inner().to_string(),
            })?;
        row_to_device(&row)
    }

    async fn create(&self, device: &Device) -> DomainResult<Device> {
        let result = sqlx::query(
            "INSERT INTO cfg_devices (device_type_id, device_metavalue_id) VALUES (?, ?)",
        )
        .bind(device.device_type_id.into_inner())
        .bind(device.metadata.id.into_inner())
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("Device", e))?;

        self.get_by_id(DeviceId::new(result.last_insert_rowid())).await
    }

    async fn delete(&self, id: DeviceId) -> DomainResult<u64> {
        let result = sqlx::query("DELETE FROM cfg_devices WHERE id = ?")
            .bind(id.into_inner())
            .execute(&self.pool)
            .await
            .map_err(|e| map_db_err("Device", e))?;
        Ok(result.rows_affected())
    }
}

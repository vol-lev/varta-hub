use std::collections::HashMap;

use async_trait::async_trait;
use sqlx::{Row, SqlitePool};

use varta_domain::{
    error::{DomainError, DomainResult},
    models::device_type::{DeviceType, DeviceTypeId},
    models::metadata::{MetaValueId, Metadata},
    ports::device_type_repository::DeviceTypeRepository,
};

use crate::error::map_db_err;

pub struct SqliteDeviceTypeRepo {
    pool: SqlitePool,
}

impl SqliteDeviceTypeRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

fn row_to_device_type(row: &sqlx::sqlite::SqliteRow) -> DomainResult<DeviceType> {
    let id: i64 = row.get("id");
    let name: String = row.get("name");

    let definition = match row.try_get::<Option<String>, _>("definition") {
        Ok(Some(s)) => Some(
            serde_json::from_str(&s).map_err(|e| DomainError::Internal(Box::new(e)))?,
        ),
        _ => None,
    };

    let base_metadata = match row.try_get::<i64, _>("meta_id") {
        Ok(meta_id) => {
            let data: String = row.get("meta_data");
            let tags: HashMap<String, String> =
                serde_json::from_str(&data).map_err(|e| DomainError::Internal(Box::new(e)))?;
            Some(Metadata {
                id: MetaValueId::new(meta_id),
                tags,
            })
        }
        Err(_) => None,
    };

    Ok(DeviceType {
        id: DeviceTypeId::new(id),
        name,
        definition,
        base_metadata,
    })
}

const SELECT: &str = "
    SELECT dt.id, dt.name, dt.definition,
           mv.id AS meta_id, mv.data AS meta_data
    FROM cfg_device_types dt
    LEFT JOIN cfg_meta_values mv ON mv.id = dt.base_metavalue_id";

#[async_trait]
impl DeviceTypeRepository for SqliteDeviceTypeRepo {
    async fn get_all(&self) -> DomainResult<Vec<DeviceType>> {
        let rows = sqlx::query(SELECT)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| map_db_err("DeviceType", e))?;
        rows.iter().map(row_to_device_type).collect()
    }

    async fn get_by_id(&self, id: DeviceTypeId) -> DomainResult<DeviceType> {
        let q = format!("{SELECT} WHERE dt.id = ?");
        let row = sqlx::query(&q)
            .bind(id.into_inner())
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| map_db_err("DeviceType", e))?
            .ok_or_else(|| DomainError::NotFound {
                entity: "DeviceType",
                id: id.into_inner().to_string(),
            })?;
        row_to_device_type(&row)
    }

    async fn create(&self, device_type: &DeviceType) -> DomainResult<DeviceType> {
        let definition = device_type
            .definition
            .as_ref()
            .map(|v| serde_json::to_string(v).map_err(|e| DomainError::Internal(Box::new(e))))
            .transpose()?;
        let meta_id = device_type.base_metadata.as_ref().map(|m| m.id.into_inner());

        let result = sqlx::query(
            "INSERT INTO cfg_device_types (name, definition, base_metavalue_id) VALUES (?, ?, ?)",
        )
        .bind(&device_type.name)
        .bind(definition)
        .bind(meta_id)
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("DeviceType", e))?;

        self.get_by_id(DeviceTypeId::new(result.last_insert_rowid())).await
    }

    async fn delete(&self, id: DeviceTypeId) -> DomainResult<u64> {
        let result = sqlx::query("DELETE FROM cfg_device_types WHERE id = ?")
            .bind(id.into_inner())
            .execute(&self.pool)
            .await
            .map_err(|e| map_db_err("DeviceType", e))?;
        Ok(result.rows_affected())
    }
}

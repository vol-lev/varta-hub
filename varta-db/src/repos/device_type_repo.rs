use async_trait::async_trait;
use sqlx::SqlitePool;
use varta_domain::error::{DomainError, DomainResult};
use varta_domain::models::device_type::{
    CreateDeviceType, DeviceType, DeviceTypeId, ModelId, UpdateDeviceType, Vendor,
};
use varta_domain::models::metadata::{MetaValueId, Metadata};
use varta_domain::ports::device_type_repository::DeviceTypeRepository;

use crate::db_rows::DeviceTypeRow;
use crate::error::map_db_err;

pub struct SqliteDeviceTypeRepo {
    pool: SqlitePool,
}

impl SqliteDeviceTypeRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl DeviceTypeRepository for SqliteDeviceTypeRepo {
    async fn get_all(&self) -> DomainResult<Vec<DeviceType>> {
        let rows = sqlx::query_as!(
            DeviceTypeRow,
            r#"SELECT dt.id AS "id!", dt.vendor AS "vendor!", dt.name AS "name!", dt.definition, dt.model_id,
                    mv.id AS meta_id, mv.data AS meta_data
             FROM cfg_device_types dt
             LEFT JOIN cfg_meta_values mv ON mv.id = dt.base_metavalue_id"#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_db_err("DeviceType", e))?;
        rows.into_iter().map(DeviceTypeRow::into_domain).collect()
    }

    async fn get_by_id(&self, id: DeviceTypeId) -> DomainResult<DeviceType> {
        let id_val = id.into_inner();
        sqlx::query_as!(
            DeviceTypeRow,
            r#"SELECT dt.id AS "id!", dt.vendor AS "vendor!", dt.name AS "name!", dt.definition, dt.model_id,
                    mv.id AS meta_id, mv.data AS meta_data
             FROM cfg_device_types dt
             LEFT JOIN cfg_meta_values mv ON mv.id = dt.base_metavalue_id
             WHERE dt.id = $1"#,
            id_val
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_db_err("DeviceType", e))?
        .ok_or_else(|| DomainError::NotFound {
            entity: "DeviceType",
            id: id_val.to_string(),
        })?
        .into_domain()
    }

    async fn create(&self, input: &CreateDeviceType) -> DomainResult<DeviceType> {
        let vendor = input.vendor.as_ref();
        let name = input.name.clone().into_inner();
        let definition = if input.definition.is_empty() {
            None
        } else {
            Some(
                serde_json::to_string(&input.definition)
                    .map_err(|e| DomainError::Internal(Box::new(e)))?,
            )
        };
        let meta_id = input.base_metadata.as_ref().map(|m| m.id().into_inner());
        let model_id = input.model_id.as_deref();
        let result = sqlx::query!(
            "INSERT INTO cfg_device_types (vendor, name, definition, base_metavalue_id, model_id) VALUES ($1, $2, $3, $4, $5)",
            vendor,
            name,
            definition,
            meta_id,
            model_id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("DeviceType", e))?;
        self.get_by_id(DeviceTypeId::new(result.last_insert_rowid()))
            .await
    }

    async fn update(&self, input: &UpdateDeviceType) -> DomainResult<DeviceType> {
        let id_val = input.id.into_inner();
        let vendor = input.vendor.as_ref();
        let name = input.name.clone().into_inner();
        let definition = if input.definition.is_empty() {
            None
        } else {
            Some(
                serde_json::to_string(&input.definition)
                    .map_err(|e| DomainError::Internal(Box::new(e)))?,
            )
        };
        let meta_id = input
            .base_metadata
            .as_ref()
            .map(Metadata::id)
            .map(MetaValueId::into_inner);
        let model_id = input.model_id.as_deref();
        sqlx::query!(
            "UPDATE cfg_device_types SET vendor = $1, name = $2, definition = $3, base_metavalue_id = $4, model_id = $5 WHERE id = $6",
            vendor,
            name,
            definition,
            meta_id,
            model_id,
            id_val
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("DeviceType", e))?;
        self.get_by_id(input.id).await
    }

    async fn delete(&self, id: DeviceTypeId) -> DomainResult<u64> {
        let id_val = id.into_inner();
        let result = sqlx::query!("DELETE FROM cfg_device_types WHERE id = $1", id_val)
            .execute(&self.pool)
            .await
            .map_err(|e| map_db_err("DeviceType", e))?;
        Ok(result.rows_affected())
    }

    async fn find_by_vendor_and_model(
        &self,
        vendor: &Vendor,
        model_id: &ModelId,
    ) -> DomainResult<Option<DeviceType>> {
        let vendor = vendor.as_ref();
        let model_id = model_id.as_ref();
        sqlx::query_as!(
            DeviceTypeRow,
            r#"SELECT dt.id AS "id!", dt.vendor AS "vendor!", dt.name AS "name!", dt.definition, dt.model_id,
                    mv.id AS meta_id, mv.data AS meta_data
             FROM cfg_device_types dt
             LEFT JOIN cfg_meta_values mv ON mv.id = dt.base_metavalue_id
             WHERE dt.vendor = $1 AND dt.model_id = $2"#,
            vendor,
            model_id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_db_err("DeviceType", e))?
        .map(DeviceTypeRow::into_domain)
        .transpose()
    }
}

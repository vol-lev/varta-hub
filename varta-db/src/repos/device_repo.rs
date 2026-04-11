use async_trait::async_trait;
use sqlx::SqlitePool;
use varta_domain::error::{DomainError, DomainResult};
use varta_domain::models::device::{CreateDevice, Device, DeviceAddress, DeviceId, UpdateDevice};
use varta_domain::ports::device_repository::DeviceRepository;

use crate::db_rows::DeviceRow;
use crate::error::map_db_err;

pub struct SqliteDeviceRepo {
    pool: SqlitePool,
}

impl SqliteDeviceRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl DeviceRepository for SqliteDeviceRepo {
    async fn get_all(&self) -> DomainResult<Vec<Device>> {
        let rows = sqlx::query_as!(
            DeviceRow,
            r#"SELECT d.id, d.name, d.device_type_id, d.device_address,
                    d.is_active, mv.id AS meta_id, mv.data AS meta_data
             FROM cfg_devices d
             JOIN cfg_meta_values mv ON mv.id = d.device_metavalue_id"#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_db_err("Device", e))?;
        rows.into_iter().map(DeviceRow::into_domain).collect()
    }

    async fn get_by_id(&self, id: DeviceId) -> DomainResult<Device> {
        let id_val = id.into_inner();
        sqlx::query_as!(
            DeviceRow,
            r#"SELECT d.id, d.name,
                    d.device_type_id,
                    d.device_address,
                    d.is_active, mv.id AS meta_id, mv.data AS meta_data
             FROM cfg_devices d
             JOIN cfg_meta_values mv ON mv.id = d.device_metavalue_id
             WHERE d.id = $1"#,
            id_val,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_db_err("Device", e))?
        .ok_or_else(|| DomainError::NotFound {
            entity: "Device",
            id: id_val.to_string(),
        })?
        .into_domain()
    }

    async fn get_by_device_address(
        &self,
        device_address: &DeviceAddress,
    ) -> DomainResult<Option<Device>> {
        let device_address = device_address.as_ref();
        sqlx::query_as!(
            DeviceRow,
            r#"SELECT d.id AS "id!: i64", d.name,
                    d.device_type_id, d.device_address,
                    d.is_active,
                    mv.id AS "meta_id!: i64", 
                    mv.data AS "meta_data!: String"
             FROM cfg_devices d
             INNER JOIN cfg_meta_values mv ON mv.id = d.device_metavalue_id
             WHERE d.device_address = $1"#,
            device_address,
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_db_err("Device", e))?
        .map(DeviceRow::into_domain)
        .transpose()
    }

    async fn create(&self, input: &CreateDevice) -> DomainResult<Device> {
        let name = input.name.as_ref();
        let device_type_id = input.device_type_id.map(|id| id.into_inner());
        let meta_id = input.metadata.id().into_inner();
        let device_address = input.device_address.as_deref();
        let is_active = i64::from(input.is_active);
        let result = sqlx::query!(
            r#"INSERT INTO cfg_devices (name, device_type_id, device_metavalue_id, device_address, is_active)
             VALUES ($1, $2, $3, $4, $5)"#,
            name,
            device_type_id,
            meta_id,
            device_address,
            is_active,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("Device", e))?;
        self.get_by_id(DeviceId::new(result.last_insert_rowid()))
            .await
    }

    async fn update(&self, input: &UpdateDevice) -> DomainResult<Device> {
        let id_val = input.id.into_inner();
        let name = input.name.as_ref();
        let device_type_id = input.device_type_id.map(|id| id.into_inner());
        let meta_id = input.metadata.id().into_inner();
        let device_address = input.device_address.as_deref();
        let is_active = i64::from(input.is_active);
        sqlx::query!(
            r#"UPDATE cfg_devices
             SET name = $1, device_type_id = $2, device_metavalue_id = $3,
                 device_address = $4, is_active = $5
             WHERE id = $6"#,
            name,
            device_type_id,
            meta_id,
            device_address,
            is_active,
            id_val,
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("Device", e))?;
        self.get_by_id(input.id).await
    }

    async fn delete(&self, id: DeviceId) -> DomainResult<u64> {
        let id_val = id.into_inner();
        let result = sqlx::query!("DELETE FROM cfg_devices WHERE id = $1", id_val)
            .execute(&self.pool)
            .await
            .map_err(|e| map_db_err("Device", e))?;
        Ok(result.rows_affected())
    }
}

use async_trait::async_trait;
use sqlx::SqlitePool;
use varta_domain::error::{DomainError, DomainResult};
use varta_domain::models::device::DeviceId;
use varta_domain::models::sensor::{CreateSensor, Sensor, SensorId, UpdateSensor};
use varta_domain::ports::sensor_repository::SensorRepository;

use crate::db_rows::SensorRow;
use crate::error::map_db_err;

pub struct SqliteSensorRepo {
    pool: SqlitePool,
}

impl SqliteSensorRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SensorRepository for SqliteSensorRepo {
    async fn get_all(&self) -> DomainResult<Vec<Sensor>> {
        let rows = sqlx::query_as!(
            SensorRow,
            r#"SELECT s.id AS "id!", s.device_id AS "device_id!", s.key AS "key!",
                    s.sensor_name, s.metric_id AS "metric_id!",
                    smv.id AS sensor_meta_id,
                    smv.data AS sensor_meta_data,
                    emv.id AS "eff_meta_id!", emv.data AS "eff_meta_data!"
             FROM cfg_sensors s
             LEFT JOIN cfg_meta_values smv ON smv.id = s.sensor_metavalue_id
             JOIN cfg_meta_values emv ON emv.id = s.effective_metavalue_id"#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_db_err("Sensor", e))?;
        rows.into_iter().map(SensorRow::into_domain).collect()
    }

    async fn get_by_id(&self, id: SensorId) -> DomainResult<Sensor> {
        let id_val = id.into_inner();
        sqlx::query_as!(
            SensorRow,
            r#"SELECT s.id AS "id!", s.device_id AS "device_id!", s.key AS "key!",
                    s.sensor_name, s.metric_id AS "metric_id!",
                    smv.id AS sensor_meta_id,
                    smv.data AS sensor_meta_data,
                    emv.id AS "eff_meta_id!", emv.data AS "eff_meta_data!"
             FROM cfg_sensors s
             LEFT JOIN cfg_meta_values smv ON smv.id = s.sensor_metavalue_id
             JOIN cfg_meta_values emv ON emv.id = s.effective_metavalue_id
             WHERE s.id = $id"#,
            id_val
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_db_err("Sensor", e))?
        .ok_or_else(|| DomainError::NotFound {
            entity: "Sensor",
            id: id_val.to_string(),
        })?
        .into_domain()
    }

    async fn get_by_device(&self, device_id: DeviceId) -> DomainResult<Vec<Sensor>> {
        let device_id_val = device_id.into_inner();
        let rows = sqlx::query_as!(
            SensorRow,
            r#"SELECT s.id AS "id!", s.device_id AS "device_id!", s.key AS "key!",
                    s.sensor_name, s.metric_id AS "metric_id!",
                    smv.id AS sensor_meta_id,
                    smv.data AS sensor_meta_data,
                    emv.id AS "eff_meta_id!", emv.data AS "eff_meta_data!"
             FROM cfg_sensors s
             LEFT JOIN cfg_meta_values smv ON smv.id = s.sensor_metavalue_id
             JOIN cfg_meta_values emv ON emv.id = s.effective_metavalue_id
             WHERE s.device_id = $device_id"#,
            device_id_val
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_db_err("Sensor", e))?;
        rows.into_iter().map(SensorRow::into_domain).collect()
    }

    async fn create(&self, input: &CreateSensor) -> DomainResult<Sensor> {
        let device_id = input.device_id.into_inner();
        let key = input.key.clone().into_inner();
        let sensor_name = input.sensor_name.as_deref();
        let metric_id = input.metric_id.into_inner();
        let sensor_meta_id = input.metadata.as_ref().map(|m| m.id().into_inner());
        let eff_meta_id = input.effective_metadata.id().into_inner();
        let result = sqlx::query!(
            "INSERT INTO cfg_sensors (device_id, key, sensor_name, metric_id, sensor_metavalue_id, effective_metavalue_id) VALUES ($device_id, $key, $sensor_name, $metric_id, $sensor_meta_id, $eff_meta_id)",
            device_id,
            key,
            sensor_name,
            metric_id,
            sensor_meta_id,
            eff_meta_id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("Sensor", e))?;
        self.get_by_id(SensorId::new(result.last_insert_rowid()))
            .await
    }

    async fn update(&self, input: &UpdateSensor) -> DomainResult<Sensor> {
        let id_val = input.id.into_inner();
        let device_id = input.device_id.into_inner();
        let key = input.key.clone().into_inner();
        let sensor_name = input.sensor_name.as_deref();
        let metric_id = input.metric_id.into_inner();
        let sensor_meta_id = input.metadata.as_ref().map(|m| m.id().into_inner());
        let eff_meta_id = input.effective_metadata.id().into_inner();
        sqlx::query!(
            "UPDATE cfg_sensors SET device_id = $device_id, key = $key, sensor_name = $sensor_name, metric_id = $metric_id, sensor_metavalue_id = $sensor_meta_id, effective_metavalue_id = $eff_meta_id WHERE id = $id",
            device_id,
            key,
            sensor_name,
            metric_id,
            sensor_meta_id,
            eff_meta_id,
            id_val
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("Sensor", e))?;
        self.get_by_id(input.id).await
    }

    async fn delete(&self, id: SensorId) -> DomainResult<u64> {
        let id_val = id.into_inner();
        let result = sqlx::query!("DELETE FROM cfg_sensors WHERE id = $id", id_val)
            .execute(&self.pool)
            .await
            .map_err(|e| map_db_err("Sensor", e))?;
        Ok(result.rows_affected())
    }
}

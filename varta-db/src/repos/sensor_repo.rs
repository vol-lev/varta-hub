use std::collections::HashMap;

use async_trait::async_trait;
use sqlx::{Row, SqlitePool};

use varta_domain::{
    error::{DomainError, DomainResult},
    models::device::DeviceId,
    models::metadata::{MetaValueId, Metadata},
    models::metric::MetricId,
    models::sensor::{Sensor, SensorId},
    ports::sensor_repository::SensorRepository,
};

use crate::error::map_db_err;

pub struct SqliteSensorRepo {
    pool: SqlitePool,
}

impl SqliteSensorRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

fn row_to_sensor(row: &sqlx::sqlite::SqliteRow) -> DomainResult<Sensor> {
    let id: i64 = row.get("id");
    let device_id: i64 = row.get("device_id");
    let metric_id: i64 = row.get("metric_id");

    let metadata = match row.try_get::<i64, _>("sensor_meta_id") {
        Ok(meta_id) => {
            let data: String = row.get("sensor_meta_data");
            let tags: HashMap<String, String> =
                serde_json::from_str(&data).map_err(|e| DomainError::Internal(Box::new(e)))?;
            Some(Metadata {
                id: MetaValueId::new(meta_id),
                tags,
            })
        }
        Err(_) => None,
    };

    let eff_meta_id: i64 = row.get("eff_meta_id");
    let eff_meta_data: String = row.get("eff_meta_data");
    let eff_tags: HashMap<String, String> = serde_json::from_str(&eff_meta_data)
        .map_err(|e| DomainError::Internal(Box::new(e)))?;

    Ok(Sensor {
        id: SensorId::new(id),
        device_id: DeviceId::new(device_id),
        metric_id: MetricId::new(metric_id),
        metadata,
        effective_metadata: Metadata {
            id: MetaValueId::new(eff_meta_id),
            tags: eff_tags,
        },
    })
}

const SELECT: &str = "
    SELECT s.id, s.device_id, s.metric_id,
           smv.id AS sensor_meta_id, smv.data AS sensor_meta_data,
           emv.id AS eff_meta_id, emv.data AS eff_meta_data
    FROM cfg_sensors s
    LEFT JOIN cfg_meta_values smv ON smv.id = s.sensor_metavalue_id
    JOIN cfg_meta_values emv ON emv.id = s.effective_metavalue_id";

#[async_trait]
impl SensorRepository for SqliteSensorRepo {
    async fn get_all(&self) -> DomainResult<Vec<Sensor>> {
        let rows = sqlx::query(SELECT)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| map_db_err("Sensor", e))?;
        rows.iter().map(row_to_sensor).collect()
    }

    async fn get_by_id(&self, id: SensorId) -> DomainResult<Sensor> {
        let q = format!("{SELECT} WHERE s.id = ?");
        let row = sqlx::query(&q)
            .bind(id.into_inner())
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| map_db_err("Sensor", e))?
            .ok_or_else(|| DomainError::NotFound {
                entity: "Sensor",
                id: id.into_inner().to_string(),
            })?;
        row_to_sensor(&row)
    }

    async fn get_by_device(&self, device_id: DeviceId) -> DomainResult<Vec<Sensor>> {
        let q = format!("{SELECT} WHERE s.device_id = ?");
        let rows = sqlx::query(&q)
            .bind(device_id.into_inner())
            .fetch_all(&self.pool)
            .await
            .map_err(|e| map_db_err("Sensor", e))?;
        rows.iter().map(row_to_sensor).collect()
    }

    async fn create(&self, sensor: &Sensor) -> DomainResult<Sensor> {
        let sensor_meta_id = sensor.metadata.as_ref().map(|m| m.id.into_inner());
        let result = sqlx::query(
            "INSERT INTO cfg_sensors (device_id, metric_id, sensor_metavalue_id, effective_metavalue_id) VALUES (?, ?, ?, ?)",
        )
        .bind(sensor.device_id.into_inner())
        .bind(sensor.metric_id.into_inner())
        .bind(sensor_meta_id)
        .bind(sensor.effective_metadata.id.into_inner())
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("Sensor", e))?;

        self.get_by_id(SensorId::new(result.last_insert_rowid())).await
    }

    async fn delete(&self, id: SensorId) -> DomainResult<u64> {
        let result = sqlx::query("DELETE FROM cfg_sensors WHERE id = ?")
            .bind(id.into_inner())
            .execute(&self.pool)
            .await
            .map_err(|e| map_db_err("Sensor", e))?;
        Ok(result.rows_affected())
    }
}

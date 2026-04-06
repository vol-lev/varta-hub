use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, TimeZone, Utc};
use sqlx::{Row, SqlitePool};

use varta_domain::{
    error::{DomainError, DomainResult},
    models::measurement::Measurement,
    models::measurement_type::MeasurementTypeId,
    models::metadata::{MetaValueId, Metadata},
    models::sensor::SensorId,
    models::value::ChannelValue,
    ports::measurement_repository::MeasurementRepository,
};

use crate::error::map_db_err;

pub struct SqliteMeasurementRepo {
    pool: SqlitePool,
}

impl SqliteMeasurementRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

fn to_ts(dt: &DateTime<Utc>) -> i64 {
    dt.timestamp()
}

fn from_ts(ts: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(ts, 0).single().unwrap_or(DateTime::UNIX_EPOCH)
}

fn value_columns(value: &ChannelValue) -> (Option<f64>, Option<i64>, Option<String>, Option<String>) {
    match value {
        ChannelValue::Metric(v) => (Some(*v), None, None, None),
        ChannelValue::Indicator(v) => (None, Some(if *v { 1 } else { 0 }), None, None),
        ChannelValue::Status(v) => (None, None, Some(v.clone()), None),
        ChannelValue::Vector(v) => {
            (None, None, None, Some(serde_json::to_string(v).unwrap_or_default()))
        }
    }
}

fn extract_value(
    val_int: Option<f64>,
    val_bool: Option<i64>,
    val_str: Option<String>,
    val_vec: Option<String>,
) -> DomainResult<ChannelValue> {
    if let Some(v) = val_int {
        Ok(ChannelValue::Metric(v))
    } else if let Some(v) = val_bool {
        Ok(ChannelValue::Indicator(v != 0))
    } else if let Some(v) = val_str {
        Ok(ChannelValue::Status(v))
    } else if let Some(v) = val_vec {
        let vec: Vec<f64> =
            serde_json::from_str(&v).map_err(|e| DomainError::Internal(Box::new(e)))?;
        Ok(ChannelValue::Vector(vec))
    } else {
        Err(DomainError::Internal(Box::new(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "measurement has no value columns set",
        ))))
    }
}

fn row_to_measurement(row: &sqlx::sqlite::SqliteRow) -> DomainResult<Measurement> {
    let tick_ts: i64 = row.get("tick_ts");
    let reading_ts: i64 = row.get("reading_ts");
    let sensor_id: i64 = row.get("sensor_id");
    let measurement_type_id: i64 = row.get("measurement_type_id");
    let meta_id: i64 = row.get("meta_id");
    let meta_data: String = row.get("meta_data");

    let val_int: Option<f64> = row.get("val_int");
    let val_bool: Option<i64> = row.get("val_bool");
    let val_str: Option<String> = row.get("val_str");
    let val_vec: Option<String> = row.get("val_vec");

    let tags: HashMap<String, String> =
        serde_json::from_str(&meta_data).map_err(|e| DomainError::Internal(Box::new(e)))?;

    Ok(Measurement {
        tick_ts: from_ts(tick_ts),
        reading_ts: from_ts(reading_ts),
        sensor_id: SensorId::new(sensor_id),
        metadata: Metadata {
            id: MetaValueId::new(meta_id),
            tags,
        },
        measurement_type_id: MeasurementTypeId::new(measurement_type_id),
        value: extract_value(val_int, val_bool, val_str, val_vec)?,
    })
}

const INSERT: &str = "
    INSERT INTO telem_measurements
        (tick_ts, reading_ts, sensor_id, meta_value_id, measurement_type_id,
         val_int, val_bool, val_str, val_vec)
    VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)";

const SELECT: &str = "
    SELECT tm.tick_ts, tm.reading_ts, tm.sensor_id, tm.measurement_type_id,
           mv.id AS meta_id, mv.data AS meta_data,
           tm.val_int, tm.val_bool, tm.val_str, tm.val_vec
    FROM telem_measurements tm
    JOIN cfg_meta_values mv ON mv.id = tm.meta_value_id";

#[async_trait]
impl MeasurementRepository for SqliteMeasurementRepo {
    async fn insert(&self, m: &Measurement) -> DomainResult<u64> {
        let (val_int, val_bool, val_str, val_vec) = value_columns(&m.value);
        let result = sqlx::query(INSERT)
            .bind(to_ts(&m.tick_ts))
            .bind(to_ts(&m.reading_ts))
            .bind(m.sensor_id.into_inner())
            .bind(m.metadata.id.into_inner())
            .bind(m.measurement_type_id.into_inner())
            .bind(val_int)
            .bind(val_bool)
            .bind(val_str)
            .bind(val_vec)
            .execute(&self.pool)
            .await
            .map_err(|e| map_db_err("Measurement", e))?;
        Ok(result.rows_affected())
    }

    async fn insert_batch(&self, measurements: &[Measurement]) -> DomainResult<u64> {
        let mut tx = self.pool.begin().await.map_err(|e| map_db_err("Measurement", e))?;
        let mut total = 0u64;
        for m in measurements {
            let (val_int, val_bool, val_str, val_vec) = value_columns(&m.value);
            let result = sqlx::query(INSERT)
                .bind(to_ts(&m.tick_ts))
                .bind(to_ts(&m.reading_ts))
                .bind(m.sensor_id.into_inner())
                .bind(m.metadata.id.into_inner())
                .bind(m.measurement_type_id.into_inner())
                .bind(val_int)
                .bind(val_bool)
                .bind(val_str)
                .bind(val_vec)
                .execute(&mut *tx)
                .await
                .map_err(|e| map_db_err("Measurement", e))?;
            total += result.rows_affected();
        }
        tx.commit().await.map_err(|e| map_db_err("Measurement", e))?;
        Ok(total)
    }

    async fn query(
        &self,
        sensor_id: SensorId,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> DomainResult<Vec<Measurement>> {
        let q = format!(
            "{SELECT} WHERE tm.sensor_id = ? AND tm.tick_ts BETWEEN ? AND ? ORDER BY tm.tick_ts"
        );
        let rows = sqlx::query(&q)
            .bind(sensor_id.into_inner())
            .bind(to_ts(&from))
            .bind(to_ts(&to))
            .fetch_all(&self.pool)
            .await
            .map_err(|e| map_db_err("Measurement", e))?;
        rows.iter().map(row_to_measurement).collect()
    }
}

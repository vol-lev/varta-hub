use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use varta_domain::error::DomainResult;
use varta_domain::models::measurement::{
    CreateMeasurement, Measurement, MeasurementDetail, TelemetryFilter,
};
use varta_domain::models::sensor::SensorId;
use varta_domain::ports::measurement_repository::MeasurementRepository;

use crate::db_rows::{MeasurementDetailRow, MeasurementRow, sensor_value_columns};
use crate::error::map_db_err;

pub struct SqliteMeasurementRepo {
    pool: SqlitePool,
}

impl SqliteMeasurementRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl MeasurementRepository for SqliteMeasurementRepo {
    async fn insert(&self, input: &CreateMeasurement) -> DomainResult<u64> {
        let (val_int, val_bool, val_str, val_vec) = sensor_value_columns(&input.value);
        let tick_ts = input.tick_ts.timestamp_millis();
        let reading_ts = input.reading_ts.timestamp_millis();
        let sensor_id = input.sensor_id.into_inner();
        let meta_id = input.metadata.id().into_inner();
        let measurement_type_id: i64 = input.measurement_type_id.into();
        let result = sqlx::query!(
            "INSERT INTO telem_measurements
                (tick_ts, reading_ts, sensor_id, meta_value_id, measurement_type_id,
                 val_int, val_bool, val_str, val_vec)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
            tick_ts,
            reading_ts,
            sensor_id,
            meta_id,
            measurement_type_id,
            val_int,
            val_bool,
            val_str,
            val_vec
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("Measurement", e))?;
        Ok(result.rows_affected())
    }

    async fn insert_batch(&self, inputs: &[CreateMeasurement]) -> DomainResult<u64> {
        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| map_db_err("Measurement", e))?;
        let mut total = 0u64;
        for input in inputs {
            let (val_int, val_bool, val_str, val_vec) = sensor_value_columns(&input.value);
            let tick_ts = input.tick_ts.timestamp_millis();
            let reading_ts = input.reading_ts.timestamp_millis();
            let sensor_id = input.sensor_id.into_inner();
            let meta_id = input.metadata.id().into_inner();
            let measurement_type_id: i64 = input.measurement_type_id.into();
            let result = sqlx::query!(
                "INSERT INTO telem_measurements
                    (tick_ts, reading_ts, sensor_id, meta_value_id, measurement_type_id,
                     val_int, val_bool, val_str, val_vec)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
                tick_ts,
                reading_ts,
                sensor_id,
                meta_id,
                measurement_type_id,
                val_int,
                val_bool,
                val_str,
                val_vec
            )
            .execute(&mut *tx)
            .await
            .map_err(|e| map_db_err("Measurement", e))?;
            total += result.rows_affected();
        }
        tx.commit()
            .await
            .map_err(|e| map_db_err("Measurement", e))?;
        Ok(total)
    }

    async fn query(
        &self,
        sensor_id: SensorId,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> DomainResult<Vec<Measurement>> {
        let sensor_id_val = sensor_id.into_inner();
        let from_ts_val = from.timestamp_millis();
        let to_ts_val = to.timestamp_millis();
        let rows = sqlx::query_as!(
            MeasurementRow,
            r#"SELECT tm.tick_ts AS "tick_ts!", tm.reading_ts AS "reading_ts!", tm.sensor_id AS "sensor_id!",
                    tm.measurement_type_id AS "measurement_type_id!",
                    mv.id AS "meta_id!", mv.data AS "meta_data!",
                    tm.val_int, tm.val_bool, tm.val_str, tm.val_vec
             FROM telem_measurements tm
             JOIN cfg_meta_values mv ON mv.id = tm.meta_value_id
             WHERE tm.sensor_id = $1 AND tm.tick_ts BETWEEN $2 AND $3
             ORDER BY tm.tick_ts"#,
            sensor_id_val,
            from_ts_val,
            to_ts_val
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_db_err("Measurement", e))?;
        rows.into_iter().map(MeasurementRow::into_domain).collect()
    }

    async fn query_detail(&self, filter: &TelemetryFilter) -> DomainResult<Vec<MeasurementDetail>> {
        let from_ts_val = filter.from.timestamp_millis();
        let to_ts_val = filter.to.timestamp_millis();
        let sensor_id_val: Option<i64> = filter.sensor_id.map(|id| id.into_inner());
        let sensor_name_val = filter.sensor_name.as_deref();
        let device_id_val: Option<i64> = filter.device_id.map(|id| id.into_inner());
        let device_name_val = filter.device_name.as_deref();
        let rows = sqlx::query_as!(
            MeasurementDetailRow,
            r#"SELECT
                tick_ts AS "tick_ts!",
                reading_ts AS "reading_ts!",
                sensor_id AS "sensor_id!",
                sensor_name,
                device_id AS "device_id!",
                device_name AS "device_name!",
                metric_name AS "metric_name!",
                unit_symbol,
                tags_json,
                val_int, val_bool, val_str, val_vec
             FROM telem_v_telemetry
             WHERE tick_ts BETWEEN $1 AND $2
               AND ($3 IS NULL OR sensor_id = $3)
               AND ($4 IS NULL OR sensor_name = $4)
               AND ($5 IS NULL OR device_id = $5)
               AND ($6 IS NULL OR device_name = $6)
             ORDER BY tick_ts"#,
            from_ts_val,
            to_ts_val,
            sensor_id_val,
            sensor_name_val,
            device_id_val,
            device_name_val,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_db_err("Measurement", e))?;
        rows.into_iter()
            .map(MeasurementDetailRow::into_domain)
            .collect()
    }
}

use std::collections::HashMap;

use async_trait::async_trait;
use sqlx::{Row, SqlitePool};

use varta_domain::{
    error::{DomainError, DomainResult},
    models::measurement_type::MeasurementTypeId,
    models::metadata::{MetaValueId, Metadata},
    models::metric::{Metric, MetricId},
    ports::metric_repository::MetricRepository,
};

use crate::error::map_db_err;

pub struct SqliteMetricRepo {
    pool: SqlitePool,
}

impl SqliteMetricRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

fn row_to_metric(row: &sqlx::sqlite::SqliteRow) -> DomainResult<Metric> {
    let id: i64 = row.get("id");
    let name: String = row.get("name");
    let unit: String = row.get("unit");
    let measurement_type_id: i64 = row.get("measurement_type_id");

    let metadata = match row.try_get::<i64, _>("meta_id") {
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

    Ok(Metric {
        id: MetricId::new(id),
        name,
        unit,
        measurement_type_id: MeasurementTypeId::new(measurement_type_id),
        metadata,
    })
}

const SELECT: &str = "
    SELECT m.id, m.name, m.unit, m.measurement_type_id,
           mv.id AS meta_id, mv.data AS meta_data
    FROM cfg_metrics m
    LEFT JOIN cfg_meta_values mv ON mv.id = m.metric_metavalue_id";

#[async_trait]
impl MetricRepository for SqliteMetricRepo {
    async fn get_all(&self) -> DomainResult<Vec<Metric>> {
        let rows = sqlx::query(SELECT)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| map_db_err("Metric", e))?;
        rows.iter().map(row_to_metric).collect()
    }

    async fn get_by_id(&self, id: MetricId) -> DomainResult<Metric> {
        let q = format!("{SELECT} WHERE m.id = ?");
        let row = sqlx::query(&q)
            .bind(id.into_inner())
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| map_db_err("Metric", e))?
            .ok_or_else(|| DomainError::NotFound {
                entity: "Metric",
                id: id.into_inner().to_string(),
            })?;
        row_to_metric(&row)
    }

    async fn create(&self, metric: &Metric) -> DomainResult<Metric> {
        let meta_id = metric.metadata.as_ref().map(|m| m.id.into_inner());
        let result = sqlx::query(
            "INSERT INTO cfg_metrics (name, unit, measurement_type_id, metric_metavalue_id) VALUES (?, ?, ?, ?)",
        )
        .bind(&metric.name)
        .bind(&metric.unit)
        .bind(metric.measurement_type_id.into_inner())
        .bind(meta_id)
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("Metric", e))?;

        self.get_by_id(MetricId::new(result.last_insert_rowid())).await
    }

    async fn delete(&self, id: MetricId) -> DomainResult<u64> {
        let result = sqlx::query("DELETE FROM cfg_metrics WHERE id = ?")
            .bind(id.into_inner())
            .execute(&self.pool)
            .await
            .map_err(|e| map_db_err("Metric", e))?;
        Ok(result.rows_affected())
    }
}

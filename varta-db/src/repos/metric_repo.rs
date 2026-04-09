use async_trait::async_trait;
use sqlx::SqlitePool;
use varta_domain::error::{DomainError, DomainResult};
use varta_domain::models::metric::{CreateMetric, Metric, MetricId, UpdateMetric};
use varta_domain::ports::metric_repository::MetricRepository;

use crate::db_rows::MetricRow;
use crate::error::map_db_err;

pub struct SqliteMetricRepo {
    pool: SqlitePool,
}

impl SqliteMetricRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl MetricRepository for SqliteMetricRepo {
    async fn get_all(&self) -> DomainResult<Vec<Metric>> {
        let rows = sqlx::query_as!(
            MetricRow,
            r#"SELECT m.id AS "id!", m.name AS "name!", m.unit_id, m.measurement_type_id AS "measurement_type_id!",
                    mv.id AS meta_id, mv.data AS meta_data
             FROM cfg_metrics m
             LEFT JOIN cfg_meta_values mv ON mv.id = m.metric_metavalue_id"#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_db_err("Metric", e))?;
        rows.into_iter().map(MetricRow::into_domain).collect()
    }

    async fn get_by_id(&self, id: MetricId) -> DomainResult<Metric> {
        let id_val = id.into_inner();
        sqlx::query_as!(
            MetricRow,
            r#"SELECT m.id AS "id!", m.name AS "name!", m.unit_id, m.measurement_type_id AS "measurement_type_id!",
                    mv.id AS meta_id, mv.data AS meta_data
             FROM cfg_metrics m
             LEFT JOIN cfg_meta_values mv ON mv.id = m.metric_metavalue_id
             WHERE m.id = $id"#,
            id_val
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_db_err("Metric", e))?
        .ok_or_else(|| DomainError::NotFound {
            entity: "Metric",
            id: id_val.to_string(),
        })?
        .into_domain()
    }

    async fn create(&self, input: &CreateMetric) -> DomainResult<Metric> {
        let name = input.name.clone().into_inner();
        let unit_id = input.unit_id.map(|u| u.into_inner());
        let measurement_type_id: i64 = input.measurement_type_id.into();
        let meta_id = input.metadata.as_ref().map(|m| m.id().into_inner());
        let result = sqlx::query!(
            "INSERT INTO cfg_metrics (name, unit_id, measurement_type_id, metric_metavalue_id) VALUES ($name, $unit_id, $measurement_type_id, $meta_id)",
            name,
            unit_id,
            measurement_type_id,
            meta_id
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("Metric", e))?;
        self.get_by_id(MetricId::new(result.last_insert_rowid()))
            .await
    }

    async fn update(&self, input: &UpdateMetric) -> DomainResult<Metric> {
        let id_val = input.id.into_inner();
        let name = input.name.clone().into_inner();
        let unit_id = input.unit_id.map(|u| u.into_inner());
        let measurement_type_id: i64 = input.measurement_type_id.into();
        let meta_id = input.metadata.as_ref().map(|m| m.id().into_inner());
        sqlx::query!(
            "UPDATE cfg_metrics SET name = $name, unit_id = $unit_id, measurement_type_id = $measurement_type_id, metric_metavalue_id = $meta_id WHERE id = $id",
            name,
            unit_id,
            measurement_type_id,
            meta_id,
            id_val
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("Metric", e))?;
        self.get_by_id(input.id).await
    }

    async fn delete(&self, id: MetricId) -> DomainResult<u64> {
        let id_val = id.into_inner();
        let result = sqlx::query!("DELETE FROM cfg_metrics WHERE id = $id", id_val)
            .execute(&self.pool)
            .await
            .map_err(|e| map_db_err("Metric", e))?;
        Ok(result.rows_affected())
    }
}

use std::collections::HashMap;
use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use varta_domain::error::DomainError;
use varta_domain::models::measurement_type::MeasurementTypeId;
use varta_domain::models::metric::{CreateMetric, Metric, MetricId, MetricName, UpdateMetric};
use varta_domain::models::unit::UnitId;
use varta_domain::ports::metadata_repository::MetadataRepository;
use varta_domain::ports::metric_repository::MetricRepository;

use crate::app::error::AppError;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MetricResponse {
    id: i64,
    name: String,
    unit_id: Option<i64>,
    measurement_type_id: i64,
    metadata: Option<HashMap<String, String>>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateMetricRequest {
    name: String,
    unit_id: Option<i64>,
    measurement_type_id: i64,
    metadata: Option<HashMap<String, String>>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMetricRequest {
    name: String,
    unit_id: Option<i64>,
    measurement_type_id: i64,
    metadata: Option<HashMap<String, String>>,
}

fn to_response(metric: &Metric) -> MetricResponse {
    MetricResponse {
        id: metric.id().into_inner(),
        name: metric.name().clone().into_inner(),
        unit_id: metric.unit_id().map(|id| id.into_inner()),
        measurement_type_id: i64::from(metric.measurement_type_id()),
        metadata: metric.metadata().map(|m| m.tags().clone()),
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/metrics",
    responses((status = 200, body = [MetricResponse])),
    tag = "metrics"
)]
pub async fn list_metrics(
    Extension(metric_repo): Extension<Arc<dyn MetricRepository + Send + Sync>>,
) -> Result<Json<Vec<MetricResponse>>, AppError> {
    let metrics = metric_repo.get_all().await?;
    Ok(Json(metrics.iter().map(to_response).collect()))
}

#[utoipa::path(
    get,
    path = "/api/v1/metrics/{id}",
    params(("id" = i64, Path, description = "Metric id")),
    responses((status = 200, body = MetricResponse), (status = 404)),
    tag = "metrics"
)]
pub async fn get_metric(
    Path(id): Path<i64>,
    Extension(metric_repo): Extension<Arc<dyn MetricRepository + Send + Sync>>,
) -> Result<Json<MetricResponse>, AppError> {
    let metric = metric_repo.get_by_id(MetricId::new(id)).await?;
    Ok(Json(to_response(&metric)))
}

#[utoipa::path(
    post,
    path = "/api/v1/metrics",
    request_body = CreateMetricRequest,
    responses((status = 201, body = MetricResponse)),
    tag = "metrics"
)]
pub async fn create_metric(
    Extension(metric_repo): Extension<Arc<dyn MetricRepository + Send + Sync>>,
    Extension(metadata_repo): Extension<Arc<dyn MetadataRepository + Send + Sync>>,
    Json(req): Json<CreateMetricRequest>,
) -> Result<impl IntoResponse, AppError> {
    let metadata = match req.metadata {
        Some(tags) => Some(metadata_repo.upsert(&tags).await?),
        None => None,
    };

    let created = metric_repo
        .create(&CreateMetric {
            name: MetricName::new(req.name),
            unit_id: req.unit_id.map(UnitId::new),
            measurement_type_id: MeasurementTypeId::try_from(req.measurement_type_id)?,
            metadata,
        })
        .await?;

    Ok((StatusCode::CREATED, Json(to_response(&created))))
}

#[utoipa::path(
    put,
    path = "/api/v1/metrics/{id}",
    params(("id" = i64, Path, description = "Metric id")),
    request_body = UpdateMetricRequest,
    responses((status = 200, body = MetricResponse), (status = 404)),
    tag = "metrics"
)]
pub async fn update_metric(
    Path(id): Path<i64>,
    Extension(metric_repo): Extension<Arc<dyn MetricRepository + Send + Sync>>,
    Extension(metadata_repo): Extension<Arc<dyn MetadataRepository + Send + Sync>>,
    Json(req): Json<UpdateMetricRequest>,
) -> Result<Json<MetricResponse>, AppError> {
    let metadata = match req.metadata {
        Some(tags) => Some(metadata_repo.upsert(&tags).await?),
        None => None,
    };

    let updated = metric_repo
        .update(&UpdateMetric {
            id: MetricId::new(id),
            name: MetricName::new(req.name),
            unit_id: req.unit_id.map(UnitId::new),
            measurement_type_id: MeasurementTypeId::try_from(req.measurement_type_id)?,
            metadata,
        })
        .await?;

    Ok(Json(to_response(&updated)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/metrics/{id}",
    params(("id" = i64, Path, description = "Metric id")),
    responses((status = 204), (status = 404)),
    tag = "metrics"
)]
pub async fn delete_metric(
    Path(id): Path<i64>,
    Extension(metric_repo): Extension<Arc<dyn MetricRepository + Send + Sync>>,
) -> Result<StatusCode, AppError> {
    let rows = metric_repo.delete(MetricId::new(id)).await?;
    if rows == 0 {
        return Err(DomainError::NotFound {
            entity: "Metric",
            id: id.to_string(),
        }
        .into());
    }
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<()> {
    OpenApiRouter::new().routes(routes!(
        list_metrics,
        get_metric,
        create_metric,
        update_metric,
        delete_metric
    ))
}

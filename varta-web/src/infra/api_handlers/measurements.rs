use std::collections::HashMap;
use std::sync::Arc;

use axum::Json;
use axum::extract::{Extension, Path, Query};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use varta_domain::models::measurement::MeasurementDetail;
use varta_domain::models::sensor::SensorId;
use varta_domain::ports::measurement_repository::MeasurementRepository;

use crate::app::error::AppError;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MeasurementDto {
    // RFC3339 string — chrono::DateTime doesn't implement utoipa::ToSchema
    ts: String,
    reading_ts: String,
    // SensorValue serialized as a generic JSON object {type, value}
    value: Value,
    sensor_name: Option<String>,
    device_name: String,
    metric: String,
    unit: Option<String>,
    tags: HashMap<String, String>,
}

impl From<MeasurementDetail> for MeasurementDto {
    fn from(d: MeasurementDetail) -> Self {
        let value = serde_json::to_value(&d.value).unwrap_or(Value::Null);
        Self {
            ts: d.tick_ts.to_rfc3339(),
            reading_ts: d.reading_ts.to_rfc3339(),
            value,
            sensor_name: d.sensor_name,
            device_name: d.device_name,
            metric: d.metric,
            unit: d.unit,
            tags: d.tags,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct TimeRangeQuery {
    from: Option<DateTime<Utc>>,
    to: Option<DateTime<Utc>>,
}

#[utoipa::path(
    get,
    path = "/api/v1/sensors/{sensor_id}/measurements",
    params(
        ("sensor_id" = i64, Path, description = "Sensor ID"),
        ("from" = Option<String>, Query, description = "Start time (RFC3339), default: now - 1h"),
        ("to" = Option<String>, Query, description = "End time (RFC3339), default: now"),
    ),
    responses((status = 200, body = [MeasurementDto])),
    tag = "sensors"
)]
pub async fn get_measurements(
    Path(sensor_id): Path<i64>,
    Query(range): Query<TimeRangeQuery>,
    Extension(repo): Extension<Arc<dyn MeasurementRepository>>,
) -> Result<Json<Vec<MeasurementDto>>, AppError> {
    let to = range.to.unwrap_or_else(Utc::now);
    let from = range
        .from
        .unwrap_or_else(|| to - chrono::Duration::hours(1));
    let rows = repo
        .query_detail(SensorId::new(sensor_id), from, to)
        .await
        .map_err(AppError::Domain)?;
    Ok(Json(rows.into_iter().map(MeasurementDto::from).collect()))
}

pub fn router(repo: Arc<dyn MeasurementRepository>) -> OpenApiRouter<()> {
    OpenApiRouter::new()
        .routes(routes!(get_measurements))
        .layer(Extension(repo))
}

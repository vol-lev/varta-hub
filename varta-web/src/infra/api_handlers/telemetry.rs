use std::collections::HashMap;
use std::sync::Arc;

use axum::Json;
use axum::extract::{Extension, Query};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use varta_domain::models::device::{DeviceId, DeviceName};
use varta_domain::models::measurement::{MeasurementDetail, TelemetryFilter};
use varta_domain::models::sensor::{SensorId, SensorName};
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
            sensor_name: d.sensor_name.map(|n| n.into_inner()),
            device_name: d.device_name.into_inner(),
            metric: d.metric,
            unit: d.unit,
            tags: d.tags,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct TelemetryQuery {
    from: Option<DateTime<Utc>>,
    to: Option<DateTime<Utc>>,
    device_id: Option<i64>,
    device_name: Option<String>,
    sensor_id: Option<i64>,
    sensor_name: Option<String>,
}

#[utoipa::path(
    get,
    path = "/api/v1/telemetry",
    params(
        ("from" = Option<String>, Query, description = "Start time (RFC3339), default: now - 1h"),
        ("to" = Option<String>, Query, description = "End time (RFC3339), default: now"),
        ("device_id" = Option<i64>, Query, description = "Filter by device ID"),
        ("device_name" = Option<String>, Query, description = "Filter by device name"),
        ("sensor_id" = Option<i64>, Query, description = "Filter by sensor ID"),
        ("sensor_name" = Option<String>, Query, description = "Filter by sensor name"),
    ),
    responses((status = 200, body = [MeasurementDto])),
    tag = "telemetry"
)]
pub async fn get_telemetry(
    Query(q): Query<TelemetryQuery>,
    Extension(repo): Extension<Arc<dyn MeasurementRepository>>,
) -> Result<Json<Vec<MeasurementDto>>, AppError> {
    let to = q.to.unwrap_or_else(Utc::now);
    let from = q.from.unwrap_or_else(|| to - chrono::Duration::hours(1));
    let filter = TelemetryFilter {
        from,
        to,
        device_id: q.device_id.map(DeviceId::from),
        device_name: q.device_name.map(DeviceName::from),
        sensor_id: q.sensor_id.map(SensorId::from),
        sensor_name: q.sensor_name.map(SensorName::from),
    };
    let rows = repo.query_detail(&filter).await.map_err(AppError::Domain)?;
    Ok(Json(rows.into_iter().map(MeasurementDto::from).collect()))
}

pub fn router(repo: Arc<dyn MeasurementRepository>) -> OpenApiRouter<()> {
    OpenApiRouter::new()
        .routes(routes!(get_telemetry))
        .layer(Extension(repo))
}

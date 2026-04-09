use std::collections::HashMap;

use axum::Extension;
use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use varta_domain::models::device::DeviceId;
use varta_domain::models::metric::MetricId;
use varta_domain::models::sensor::{Sensor, SensorId};

use crate::app::error::AppError;
use crate::app::state_keeper::StateHandle;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SensorResponse {
    id: i64,
    device_id: i64,
    key: String,
    sensor_name: Option<String>,
    metric_id: i64,
    metadata: Option<HashMap<String, String>>,
    effective_metadata: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateSensorRequest {
    key: String,
    sensor_name: Option<String>,
    metric_id: i64,
    metadata: Option<HashMap<String, String>>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSensorRequest {
    key: String,
    sensor_name: Option<String>,
    metric_id: i64,
    metadata: Option<HashMap<String, String>>,
}

fn to_response(sensor: &Sensor) -> SensorResponse {
    SensorResponse {
        id: sensor.id().into_inner(),
        device_id: sensor.device_id().into_inner(),
        key: sensor.key().clone().into_inner(),
        sensor_name: sensor.sensor_name().map(str::to_string),
        metric_id: sensor.metric_id().into_inner(),
        metadata: sensor.metadata().map(|m| m.tags().clone()),
        effective_metadata: sensor.effective_metadata().tags().clone(),
    }
}

#[utoipa::path(
    post,
    path = "/api/v1/devices/{device_id}/sensors",
    params(("device_id" = i64, Path, description = "Device id")),
    request_body = CreateSensorRequest,
    responses((status = 201, body = SensorResponse), (status = 404)),
    tag = "sensors"
)]
pub async fn create_sensor(
    Path(device_id): Path<i64>,
    Extension(state): Extension<StateHandle>,
    Json(req): Json<CreateSensorRequest>,
) -> Result<impl IntoResponse, AppError> {
    let sensor = state
        .create_sensor(
            DeviceId::new(device_id),
            req.key,
            req.sensor_name,
            MetricId::new(req.metric_id),
            req.metadata,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(to_response(&sensor))))
}

#[utoipa::path(
    get,
    path = "/api/v1/sensors/{id}",
    params(("id" = i64, Path, description = "Sensor id")),
    responses((status = 200, body = SensorResponse), (status = 404)),
    tag = "sensors"
)]
pub async fn get_sensor(
    Path(id): Path<i64>,
    Extension(state): Extension<StateHandle>,
) -> Result<Json<SensorResponse>, AppError> {
    let sensor = state.get_sensor(SensorId::new(id)).await?;
    Ok(Json(to_response(&sensor)))
}

#[utoipa::path(
    put,
    path = "/api/v1/sensors/{id}",
    params(("id" = i64, Path, description = "Sensor id")),
    request_body = UpdateSensorRequest,
    responses((status = 200, body = SensorResponse), (status = 404)),
    tag = "sensors"
)]
pub async fn update_sensor(
    Path(id): Path<i64>,
    Extension(state): Extension<StateHandle>,
    Json(req): Json<UpdateSensorRequest>,
) -> Result<Json<SensorResponse>, AppError> {
    let sensor = state
        .update_sensor(
            SensorId::new(id),
            req.key,
            req.sensor_name,
            MetricId::new(req.metric_id),
            req.metadata,
        )
        .await?;
    Ok(Json(to_response(&sensor)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/sensors/{id}",
    params(("id" = i64, Path, description = "Sensor id")),
    responses((status = 204), (status = 404)),
    tag = "sensors"
)]
pub async fn delete_sensor(
    Path(id): Path<i64>,
    Extension(state): Extension<StateHandle>,
) -> Result<StatusCode, AppError> {
    state.delete_sensor(SensorId::new(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<()> {
    OpenApiRouter::new().routes(routes!(create_sensor, get_sensor, update_sensor, delete_sensor))
}

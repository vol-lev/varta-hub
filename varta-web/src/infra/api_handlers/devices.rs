use std::collections::HashMap;

use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use varta_domain::models::device::{Device, DeviceId};
use varta_domain::models::device_type::DeviceTypeId;
use varta_domain::models::metric::MetricId;
use varta_domain::models::sensor::{Sensor, SensorId};

use crate::app::error::AppError;
use crate::app::state_keeper::StateHandle;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeviceResponse {
    id: i64,
    name: String,
    device_type_id: Option<i64>,
    device_address: Option<String>,
    is_active: bool,
    metadata: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateDeviceRequest {
    name: String,
    device_type_id: Option<i64>,
    device_address: Option<String>,
    is_active: bool,
    #[serde(default)]
    metadata: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDeviceRequest {
    name: String,
    device_type_id: Option<i64>,
    device_address: Option<String>,
    is_active: bool,
    #[serde(default)]
    metadata: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PatchDeviceRequest {
    is_active: bool,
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

fn device_to_response(device: &Device) -> DeviceResponse {
    DeviceResponse {
        id: device.id().into_inner(),
        name: device.name().to_string(),
        device_type_id: device.device_type_id().map(|id| id.into_inner()),
        device_address: device.device_address().map(|a| a.to_string()),
        is_active: device.is_active(),
        metadata: device.metadata().tags().clone(),
    }
}

fn sensor_to_response(sensor: &Sensor) -> SensorResponse {
    SensorResponse {
        id: sensor.id().into_inner(),
        device_id: sensor.device_id().into_inner(),
        key: sensor.key().clone().into_inner(),
        sensor_name: sensor.sensor_name().map(|n| n.to_string()),
        metric_id: sensor.metric_id().into_inner(),
        metadata: sensor.metadata().map(|m| m.tags().clone()),
        effective_metadata: sensor.effective_metadata().tags().clone(),
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/devices",
    responses((status = 200, body = [DeviceResponse])),
    tag = "devices"
)]
pub async fn list_devices(
    Extension(state): Extension<StateHandle>,
) -> Result<Json<Vec<DeviceResponse>>, AppError> {
    let devices = state.list_devices().await?;
    Ok(Json(devices.iter().map(device_to_response).collect()))
}

#[utoipa::path(
    get,
    path = "/api/v1/devices/{id}",
    params(("id" = i64, Path, description = "Device id")),
    responses((status = 200, body = DeviceResponse), (status = 404)),
    tag = "devices"
)]
pub async fn get_device(
    Path(id): Path<i64>,
    Extension(state): Extension<StateHandle>,
) -> Result<Json<DeviceResponse>, AppError> {
    let device = state.get_device(DeviceId::new(id)).await?;
    Ok(Json(device_to_response(&device)))
}

#[utoipa::path(
    put,
    path = "/api/v1/devices/{id}",
    params(("id" = i64, Path, description = "Device id")),
    request_body = UpdateDeviceRequest,
    responses((status = 200, body = DeviceResponse), (status = 404)),
    tag = "devices"
)]
pub async fn update_device(
    Path(id): Path<i64>,
    Extension(state): Extension<StateHandle>,
    Json(req): Json<UpdateDeviceRequest>,
) -> Result<Json<DeviceResponse>, AppError> {
    let device = state
        .update_device(
            DeviceId::new(id),
            req.name,
            req.device_type_id
                .map(varta_domain::models::device_type::DeviceTypeId::new),
            req.device_address,
            req.is_active,
            req.metadata,
        )
        .await?;
    Ok(Json(device_to_response(&device)))
}

#[utoipa::path(
    patch,
    path = "/api/v1/devices/{id}",
    params(("id" = i64, Path, description = "Device id")),
    request_body = PatchDeviceRequest,
    responses((status = 200, body = DeviceResponse), (status = 404)),
    tag = "devices"
)]
pub async fn patch_device(
    Path(id): Path<i64>,
    Extension(state): Extension<StateHandle>,
    Json(req): Json<PatchDeviceRequest>,
) -> Result<Json<DeviceResponse>, AppError> {
    let id = DeviceId::new(id);
    let current = state.get_device(id).await?;
    let device = state
        .update_device(
            id,
            current.name().to_string(),
            current.device_type_id(),
            current.device_address().map(|a| a.to_string()),
            req.is_active,
            current.metadata().tags().clone(),
        )
        .await?;
    Ok(Json(device_to_response(&device)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/devices/{id}",
    params(("id" = i64, Path, description = "Device id")),
    responses((status = 204), (status = 404)),
    tag = "devices"
)]
pub async fn delete_device(
    Path(id): Path<i64>,
    Extension(state): Extension<StateHandle>,
) -> Result<StatusCode, AppError> {
    state.delete_device(DeviceId::new(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/api/v1/devices/{device_id}/sensors",
    params(("device_id" = i64, Path, description = "Device id")),
    responses((status = 200, body = [SensorResponse])),
    tag = "devices"
)]
pub async fn get_sensors_for_device(
    Path(device_id): Path<i64>,
    Extension(state): Extension<StateHandle>,
) -> Result<Json<Vec<SensorResponse>>, AppError> {
    let sensors = state
        .get_sensors_for_device(DeviceId::new(device_id))
        .await?;
    Ok(Json(sensors.iter().map(sensor_to_response).collect()))
}

#[utoipa::path(
    post,
    path = "/api/v1/devices",
    request_body = CreateDeviceRequest,
    responses((status = 201, body = DeviceResponse)),
    tag = "devices"
)]
pub async fn create_device(
    Extension(state): Extension<StateHandle>,
    Json(req): Json<CreateDeviceRequest>,
) -> Result<impl IntoResponse, AppError> {
    let device = state
        .create_device(
            req.name,
            req.device_type_id.map(DeviceTypeId::from),
            req.device_address,
            req.is_active,
            req.metadata,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(device_to_response(&device))))
}

#[utoipa::path(
    post,
    path = "/api/v1/devices/{device_id}/sensors",
    params(("device_id" = i64, Path, description = "Device id")),
    request_body = CreateSensorRequest,
    responses((status = 201, body = SensorResponse), (status = 404)),
    tag = "devices"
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
    Ok((StatusCode::CREATED, Json(sensor_to_response(&sensor))))
}

#[utoipa::path(
    put,
    path = "/api/v1/devices/{device_id}/sensors/{sensor_id}",
    params(
        ("device_id" = i64, Path, description = "Device id"),
        ("sensor_id" = i64, Path, description = "Sensor id"),
    ),
    request_body = UpdateSensorRequest,
    responses((status = 200, body = SensorResponse), (status = 404)),
    tag = "devices"
)]
pub async fn update_sensor(
    Path((_device_id, sensor_id)): Path<(i64, i64)>,
    Extension(state): Extension<StateHandle>,
    Json(req): Json<UpdateSensorRequest>,
) -> Result<Json<SensorResponse>, AppError> {
    let sensor = state
        .update_sensor(
            SensorId::new(sensor_id),
            req.key,
            req.sensor_name,
            MetricId::new(req.metric_id),
            req.metadata,
        )
        .await?;
    Ok(Json(sensor_to_response(&sensor)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/devices/{device_id}/sensors/{sensor_id}",
    params(
        ("device_id" = i64, Path, description = "Device id"),
        ("sensor_id" = i64, Path, description = "Sensor id"),
    ),
    responses((status = 204), (status = 404)),
    tag = "devices"
)]
pub async fn delete_sensor(
    Path((_device_id, sensor_id)): Path<(i64, i64)>,
    Extension(state): Extension<StateHandle>,
) -> Result<StatusCode, AppError> {
    state.delete_sensor(SensorId::new(sensor_id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<()> {
    OpenApiRouter::new()
        .routes(routes!(list_devices, create_device))
        .routes(routes!(
            get_device,
            update_device,
            patch_device,
            delete_device
        ))
        .routes(routes!(get_sensors_for_device, create_sensor))
        .routes(routes!(update_sensor, delete_sensor))
}

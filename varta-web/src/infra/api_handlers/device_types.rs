use std::collections::HashMap;
use std::sync::Arc;

use axum::extract::Path;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use varta_domain::models::device_type::{
    CreateDeviceType, DeviceType, DeviceTypeId, DeviceTypeName, ModelId, SensorDefinition,
    SensorKey, UpdateDeviceType, Vendor,
};
use varta_domain::models::metric::MetricId;
use varta_domain::ports::metadata_repository::MetadataRepository;
use varta_domain::ports::metric_repository::MetricRepository;

use crate::app::error::AppError;
use crate::app::state_keeper::StateHandle;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SensorDefinitionDto {
    key: String,
    metric_id: i64,
    #[serde(default)]
    tags: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct DeviceTypeResponse {
    id: i64,
    vendor: String,
    name: String,
    definition: Vec<SensorDefinitionDto>,
    base_metadata: Option<HashMap<String, String>>,
    model_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CreateDeviceTypeRequest {
    vendor: String,
    name: String,
    #[serde(default)]
    definition: Vec<SensorDefinitionDto>,
    base_metadata: Option<HashMap<String, String>>,
    model_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDeviceTypeRequest {
    vendor: String,
    name: String,
    #[serde(default)]
    definition: Vec<SensorDefinitionDto>,
    base_metadata: Option<HashMap<String, String>>,
    model_id: Option<String>,
}

fn to_response(device_type: &DeviceType) -> DeviceTypeResponse {
    let definition = device_type
        .definition()
        .iter()
        .map(|d| SensorDefinitionDto {
            key: d.key().clone().into_inner(),
            metric_id: d.metric().id().into_inner(),
            tags: d.tags().clone(),
        })
        .collect();

    DeviceTypeResponse {
        id: device_type.id().into_inner(),
        vendor: device_type.vendor().to_string(),
        name: device_type.name().clone().into_inner(),
        definition,
        base_metadata: device_type.base_metadata().map(|m| m.tags().clone()),
        model_id: device_type.model_id().map(|m| m.clone().into_inner()),
    }
}

async fn resolve_definition(
    metric_repo: &Arc<dyn MetricRepository + Send + Sync>,
    defs: Vec<SensorDefinitionDto>,
) -> Result<Vec<SensorDefinition>, AppError> {
    let mut out = Vec::with_capacity(defs.len());
    for def in defs {
        let metric = metric_repo.get_by_id(MetricId::new(def.metric_id)).await?;
        out.push(SensorDefinition::new(
            SensorKey::new(def.key),
            metric,
            def.tags,
        ));
    }
    Ok(out)
}

#[utoipa::path(
    get,
    path = "/api/v1/device-types",
    responses((status = 200, body = [DeviceTypeResponse])),
    tag = "device-types"
)]
pub async fn list_device_types(
    Extension(state): Extension<StateHandle>,
) -> Result<Json<Vec<DeviceTypeResponse>>, AppError> {
    let items = state.list_device_types().await?;
    Ok(Json(items.iter().map(to_response).collect()))
}

#[utoipa::path(
    get,
    path = "/api/v1/device-types/{id}",
    params(("id" = i64, Path, description = "Device type id")),
    responses((status = 200, body = DeviceTypeResponse), (status = 404)),
    tag = "device-types"
)]
pub async fn get_device_type(
    Path(id): Path<i64>,
    Extension(state): Extension<StateHandle>,
) -> Result<Json<DeviceTypeResponse>, AppError> {
    let item = state.get_device_type(DeviceTypeId::new(id)).await?;
    Ok(Json(to_response(&item)))
}

#[utoipa::path(
    post,
    path = "/api/v1/device-types",
    request_body = CreateDeviceTypeRequest,
    responses((status = 201, body = DeviceTypeResponse)),
    tag = "device-types"
)]
pub async fn create_device_type(
    Extension(state): Extension<StateHandle>,
    Extension(metric_repo): Extension<Arc<dyn MetricRepository + Send + Sync>>,
    Extension(metadata_repo): Extension<Arc<dyn MetadataRepository + Send + Sync>>,
    Json(req): Json<CreateDeviceTypeRequest>,
) -> Result<impl IntoResponse, AppError> {
    let definition = resolve_definition(&metric_repo, req.definition).await?;
    let base_metadata = match req.base_metadata {
        Some(tags) => Some(metadata_repo.upsert(&tags).await?),
        None => None,
    };

    let created = state
        .register_device_type(CreateDeviceType {
            vendor: Vendor::new(req.vendor),
            name: DeviceTypeName::new(req.name),
            definition,
            base_metadata,
            model_id: req.model_id.map(ModelId::new),
        })
        .await?;

    Ok((StatusCode::CREATED, Json(to_response(&created))))
}

#[utoipa::path(
    put,
    path = "/api/v1/device-types/{id}",
    params(("id" = i64, Path, description = "Device type id")),
    request_body = UpdateDeviceTypeRequest,
    responses((status = 200, body = DeviceTypeResponse), (status = 404)),
    tag = "device-types"
)]
pub async fn update_device_type(
    Path(id): Path<i64>,
    Extension(state): Extension<StateHandle>,
    Extension(metric_repo): Extension<Arc<dyn MetricRepository + Send + Sync>>,
    Extension(metadata_repo): Extension<Arc<dyn MetadataRepository + Send + Sync>>,
    Json(req): Json<UpdateDeviceTypeRequest>,
) -> Result<Json<DeviceTypeResponse>, AppError> {
    let definition = resolve_definition(&metric_repo, req.definition).await?;
    let base_metadata = match req.base_metadata {
        Some(tags) => Some(metadata_repo.upsert(&tags).await?),
        None => None,
    };

    let updated = state
        .update_device_type(UpdateDeviceType {
            id: DeviceTypeId::new(id),
            vendor: Vendor::new(req.vendor),
            name: DeviceTypeName::new(req.name),
            definition,
            base_metadata,
            model_id: req.model_id.map(ModelId::new),
        })
        .await?;

    Ok(Json(to_response(&updated)))
}

#[utoipa::path(
    delete,
    path = "/api/v1/device-types/{id}",
    params(("id" = i64, Path, description = "Device type id")),
    responses((status = 204), (status = 404)),
    tag = "device-types"
)]
pub async fn delete_device_type(
    Path(id): Path<i64>,
    Extension(state): Extension<StateHandle>,
) -> Result<StatusCode, AppError> {
    state.delete_device_type(DeviceTypeId::new(id)).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn router() -> OpenApiRouter<()> {
    OpenApiRouter::new()
        .routes(routes!(list_device_types, create_device_type))
        .routes(routes!(
            get_device_type,
            update_device_type,
            delete_device_type
        ))
}

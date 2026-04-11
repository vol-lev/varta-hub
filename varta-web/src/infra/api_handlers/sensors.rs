use std::collections::HashMap;

use axum::{Extension, Json};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use varta_domain::models::sensor::Sensor;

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

fn to_response(sensor: &Sensor) -> SensorResponse {
    SensorResponse {
        id: sensor.id().into_inner(),
        device_id: sensor.device_id().into_inner(),
        key: sensor.key().clone().into_inner(),
        sensor_name: sensor.sensor_name().map(|n| n.clone().into_inner()),
        metric_id: sensor.metric_id().into_inner(),
        metadata: sensor.metadata().map(|m| m.tags().clone()),
        effective_metadata: sensor.effective_metadata().tags().clone(),
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/sensors",
    responses((status = 200, body = [SensorResponse])),
    tag = "sensors"
)]
pub async fn list_sensors(
    Extension(state): Extension<StateHandle>,
) -> Result<Json<Vec<SensorResponse>>, AppError> {
    let sensors = state.list_sensors().await?;
    Ok(Json(sensors.iter().map(to_response).collect()))
}

pub fn router() -> OpenApiRouter<()> {
    OpenApiRouter::new().routes(routes!(list_sensors))
}

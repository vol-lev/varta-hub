use std::sync::Arc;

use axum::extract::Path;
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use varta_domain::models::unit::{Unit, UnitId};
use varta_domain::ports::unit_repository::UnitRepository;

use crate::app::error::AppError;

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct UnitResponse {
    id: i64,
    unit: String,
    name: Option<String>,
    symbol: Option<String>,
    description: Option<String>,
}

fn to_response(unit: &Unit) -> UnitResponse {
    UnitResponse {
        id: unit.id().into_inner(),
        unit: unit.unit().clone().into_inner(),
        name: unit.name_opt().map(str::to_string),
        symbol: unit.symbol_opt().map(str::to_string),
        description: unit.description().map(str::to_string),
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/units",
    responses((status = 200, body = [UnitResponse])),
    tag = "units"
)]
pub async fn list_units(
    Extension(unit_repo): Extension<Arc<dyn UnitRepository + Send + Sync>>,
) -> Result<Json<Vec<UnitResponse>>, AppError> {
    let units = unit_repo.get_all().await?;
    Ok(Json(units.iter().map(to_response).collect()))
}

#[utoipa::path(
    get,
    path = "/api/v1/units/{id}",
    params(("id" = i64, Path, description = "Unit id")),
    responses((status = 200, body = UnitResponse), (status = 404)),
    tag = "units"
)]
pub async fn get_unit(
    Path(id): Path<i64>,
    Extension(unit_repo): Extension<Arc<dyn UnitRepository + Send + Sync>>,
) -> Result<Json<UnitResponse>, AppError> {
    let unit = unit_repo.get_by_id(&UnitId::new(id)).await?;
    Ok(Json(to_response(&unit)))
}

pub fn router() -> OpenApiRouter<()> {
    OpenApiRouter::new()
        .routes(routes!(list_units))
        .routes(routes!(get_unit))
}

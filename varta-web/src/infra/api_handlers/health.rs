use axum::Json;
use axum::http::StatusCode;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::app::health::HealthResponse;

#[utoipa::path(
    get,
    path = "/health",
    responses((status = StatusCode::OK, body = HealthResponse)),
    tag = "health"
)]
pub async fn health_check() -> Result<Json<HealthResponse>, StatusCode> {
    Ok(Json(HealthResponse {
        status: "ok".to_string(),
    }))
}

pub fn router() -> OpenApiRouter<()> {
    OpenApiRouter::new().routes(routes!(health_check))
}

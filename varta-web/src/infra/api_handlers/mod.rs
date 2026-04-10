pub mod device_types;
pub mod devices;
pub mod error;
pub mod health;
pub mod measurements;
pub mod metrics;
pub mod openapi;
pub mod sensors;
pub mod units;

use std::sync::Arc;

use axum::{Extension, Router, http};
use openapi::ApiDoc;
use tower_http::classify::ServerErrorsFailureClass;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::trace::TraceLayer;
use tracing::{Span, field};
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;
use varta_domain::ports::measurement_repository::MeasurementRepository;
use varta_domain::ports::metadata_repository::MetadataRepository;
use varta_domain::ports::metric_repository::MetricRepository;
use varta_domain::ports::unit_repository::UnitRepository;

use crate::app::state_keeper::StateHandle;

pub fn router(
    measurement_repo: Arc<dyn MeasurementRepository>,
) -> (Router, utoipa::openapi::OpenApi) {
    let app = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(health::router())
        .merge(device_types::router())
        .merge(devices::router())
        .merge(sensors::router())
        .merge(metrics::router())
        .merge(units::router())
        .merge(measurements::router(measurement_repo));
    app.split_for_parts()
}

pub async fn serve<F>(
    listener: tokio::net::TcpListener,
    shutdown_signal: F,
    state: StateHandle,
    metric_repo: Arc<dyn MetricRepository + Send + Sync>,
    unit_repo: Arc<dyn UnitRepository + Send + Sync>,
    metadata_repo: Arc<dyn MetadataRepository + Send + Sync>,
    measurement_repo: Arc<dyn MeasurementRepository>,
) -> anyhow::Result<()>
where
    F: std::future::Future<Output = ()> + Send + 'static,
{
    let (app, spec) = router(measurement_repo);
    let app = app
        .layer(Extension(state))
        .layer(Extension(metric_repo))
        .layer(Extension(unit_repo))
        .layer(Extension(metadata_repo))
        .merge(SwaggerUi::new("/swagger-ui").url("/openapi.json", spec))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &http::Request<_>| {
                    let request_id = request
                        .headers()
                        .get("x-request-id")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("-");
                    tracing::info_span!(
                        "HTTP request",
                        method = %request.method(),
                        uri = %request.uri(),
                        request_id = %request_id,
                        status = field::Empty,
                        duration_ms = field::Empty,
                        error = field::Empty,
                    )
                })
                .on_response(
                    |response: &http::Response<_>, duration: std::time::Duration, span: &Span| {
                        span.record("status", response.status().as_u16());
                        span.record("duration_ms", duration.as_millis() as u64);
                    },
                )
                .on_failure(
                    |error: ServerErrorsFailureClass,
                     duration: std::time::Duration,
                     span: &Span| {
                        span.record("error", error.to_string());
                        span.record("duration_ms", duration.as_millis() as u64);
                    },
                ),
        )
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid));

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal)
        .await?;
    Ok(())
}

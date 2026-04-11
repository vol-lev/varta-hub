pub mod error;
pub mod health;
pub mod openapi;

use axum::{Extension, Router, http};
use openapi::ApiDoc;
use tower_http::classify::ServerErrorsFailureClass;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};
use tower_http::trace::TraceLayer;
use tracing::{Span, field};
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_swagger_ui::SwaggerUi;

use crate::app::state_keeper::StateHandle;

pub fn router() -> (Router, utoipa::openapi::OpenApi) {
    let app = OpenApiRouter::with_openapi(ApiDoc::openapi()).merge(health::router());
    app.split_for_parts()
}

pub async fn serve<F>(
    listener: tokio::net::TcpListener,
    shutdown_signal: F,
    state: StateHandle,
) -> anyhow::Result<()>
where
    F: std::future::Future<Output = ()> + Send + 'static,
{
    let (app, spec) = router();
    let app = app
        .layer(Extension(state))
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

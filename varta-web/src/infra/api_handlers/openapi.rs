use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    tags((name = "health", description = "Service health")),
    info(title = "varta-web API", version = "0.1.0")
)]
pub struct ApiDoc;

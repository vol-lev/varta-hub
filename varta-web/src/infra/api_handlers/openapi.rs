use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    tags(
        (name = "health", description = "Service health"),
        (name = "device-types", description = "Device type CRUD operations"),
        (name = "devices", description = "Device list/get/update/delete operations"),
        (name = "sensors", description = "Sensor CRUD operations"),
        (name = "metrics", description = "Metric CRUD operations"),
        (name = "units", description = "Read-only unit endpoints")
    ),
    info(title = "Varta API", version = "0.1.0")
)]
pub struct ApiDoc;

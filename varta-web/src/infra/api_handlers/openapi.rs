use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        super::health::health_check,
        super::device_types::list_device_types,
        super::device_types::get_device_type,
        super::device_types::create_device_type,
        super::device_types::update_device_type,
        super::device_types::delete_device_type,
        super::devices::list_devices,
        super::devices::get_device,
        super::devices::update_device,
        super::devices::delete_device,
        super::devices::get_sensors_for_device,
        super::sensors::create_sensor,
        super::sensors::get_sensor,
        super::sensors::update_sensor,
        super::sensors::delete_sensor,
        super::metrics::list_metrics,
        super::metrics::get_metric,
        super::metrics::create_metric,
        super::metrics::update_metric,
        super::metrics::delete_metric,
        super::units::list_units,
        super::units::get_unit
    ),
    tags(
        (name = "health", description = "Service health"),
        (name = "device-types", description = "Device type CRUD operations"),
        (name = "devices", description = "Device list/get/update/delete operations"),
        (name = "sensors", description = "Sensor CRUD operations"),
        (name = "metrics", description = "Metric CRUD operations"),
        (name = "units", description = "Read-only unit endpoints")
    ),
    info(title = "varta-web API", version = "0.1.0")
)]
pub struct ApiDoc;

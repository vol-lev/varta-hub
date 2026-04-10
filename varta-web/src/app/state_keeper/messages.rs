use std::collections::HashMap;

use tokio::sync::oneshot;
use varta_domain::error::DomainError;
use varta_domain::models::device::{Device, DeviceAggregate, DeviceId};
use varta_domain::models::device_type::{
    CreateDeviceType, DeviceType, DeviceTypeId, SensorKey, UpdateDeviceType,
};
use varta_domain::models::metric::MetricId;
use varta_domain::models::sensor::{Sensor, SensorId};
use varta_domain::models::snapshot::SystemInstant;
use varta_domain::models::value::SensorValue;

#[derive(Debug, thiserror::Error)]
pub enum StateError {
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error("actor channel closed")]
    ChannelClosed,
}

pub enum Command {
    // Device types
    ListDeviceTypes {
        reply: oneshot::Sender<Result<Vec<DeviceType>, DomainError>>,
    },
    GetDeviceType {
        id: DeviceTypeId,
        reply: oneshot::Sender<Result<DeviceType, DomainError>>,
    },
    RegisterDeviceType {
        device_type: CreateDeviceType,
        reply: oneshot::Sender<Result<DeviceType, DomainError>>,
    },
    UpdateDeviceType {
        input: UpdateDeviceType,
        reply: oneshot::Sender<Result<DeviceType, DomainError>>,
    },
    DeleteDeviceType {
        id: DeviceTypeId,
        reply: oneshot::Sender<Result<(), DomainError>>,
    },

    // Devices
    ListDevices {
        reply: oneshot::Sender<Result<Vec<Device>, DomainError>>,
    },
    GetDevice {
        id: DeviceId,
        reply: oneshot::Sender<Result<Device, DomainError>>,
    },
    RegisterDevice {
        device_type_id: DeviceTypeId,
        device_name: String,
        metadata_tags: HashMap<String, String>,
        reply: oneshot::Sender<Result<DeviceAggregate, DomainError>>,
    },
    UpdateDevice {
        id: DeviceId,
        name: String,
        device_type_id: Option<DeviceTypeId>,
        device_address: Option<String>,
        is_active: bool,
        metadata_tags: HashMap<String, String>,
        reply: oneshot::Sender<Result<Device, DomainError>>,
    },
    DeleteDevice {
        id: DeviceId,
        reply: oneshot::Sender<Result<(), DomainError>>,
    },
    GetSensorsForDevice {
        device_id: DeviceId,
        reply: oneshot::Sender<Result<Vec<Sensor>, DomainError>>,
    },

    CreateDevice {
        name: String,
        device_type_id: Option<DeviceTypeId>,
        device_address: Option<String>,
        is_active: bool,
        metadata_tags: HashMap<String, String>,
        reply: oneshot::Sender<Result<Device, DomainError>>,
    },

    // Sensors
    CreateSensor {
        device_id: DeviceId,
        key: String,
        sensor_name: Option<String>,
        metric_id: MetricId,
        metadata_tags: Option<HashMap<String, String>>,
        reply: oneshot::Sender<Result<Sensor, DomainError>>,
    },
    GetSensor {
        id: SensorId,
        reply: oneshot::Sender<Result<Sensor, DomainError>>,
    },
    UpdateSensor {
        id: SensorId,
        key: String,
        sensor_name: Option<String>,
        metric_id: MetricId,
        metadata_tags: Option<HashMap<String, String>>,
        reply: oneshot::Sender<Result<Sensor, DomainError>>,
    },
    DeleteSensor {
        id: SensorId,
        reply: oneshot::Sender<Result<(), DomainError>>,
    },
    ListSensors {
        reply: oneshot::Sender<Result<Vec<Sensor>, DomainError>>,
    },

    // Existing async ingest commands
    AnnounceDevice {
        device_address: String,
        friendly_name: String,
        vendor: Option<String>,
        model_id: Option<String>,
    },
    UpdateSensorValue {
        device_name: String,
        sensor_key: SensorKey,
        value: SensorValue,
    },
    GetSnapshot {
        reply: oneshot::Sender<SystemInstant>,
    },
}

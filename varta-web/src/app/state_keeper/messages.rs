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
    #[error("unknown device type id {0:?}")]
    UnknownDeviceType(DeviceTypeId),
    #[error("unknown device: {0}")]
    UnknownDevice(String),
    #[error("unknown sensor key '{0}' on device '{1}'")]
    UnknownSensor(String, String),
    #[error("duplicate device type: {0}")]
    DuplicateDeviceType(String),
    #[error("duplicate device: {0}")]
    DuplicateDevice(String),
    #[error("device {0:?} is already active")]
    AlreadyActive(varta_domain::models::device::DeviceId),
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error("actor channel closed")]
    ChannelClosed,
}

pub enum Command {
    // Device types
    ListDeviceTypes {
        reply: oneshot::Sender<Result<Vec<DeviceType>, StateError>>,
    },
    GetDeviceType {
        id: DeviceTypeId,
        reply: oneshot::Sender<Result<DeviceType, StateError>>,
    },
    RegisterDeviceType {
        device_type: CreateDeviceType,
        reply: oneshot::Sender<Result<DeviceType, StateError>>,
    },
    UpdateDeviceType {
        input: UpdateDeviceType,
        reply: oneshot::Sender<Result<DeviceType, StateError>>,
    },
    DeleteDeviceType {
        id: DeviceTypeId,
        reply: oneshot::Sender<Result<(), StateError>>,
    },

    // Devices
    ListDevices {
        reply: oneshot::Sender<Result<Vec<Device>, StateError>>,
    },
    GetDevice {
        id: DeviceId,
        reply: oneshot::Sender<Result<Device, StateError>>,
    },
    RegisterDevice {
        device_type_id: DeviceTypeId,
        device_name: String,
        metadata_tags: HashMap<String, String>,
        reply: oneshot::Sender<Result<DeviceAggregate, StateError>>,
    },
    UpdateDevice {
        id: DeviceId,
        name: String,
        device_type_id: Option<DeviceTypeId>,
        device_address: Option<String>,
        is_active: bool,
        metadata_tags: HashMap<String, String>,
        reply: oneshot::Sender<Result<Device, StateError>>,
    },
    DeleteDevice {
        id: DeviceId,
        reply: oneshot::Sender<Result<(), StateError>>,
    },
    GetSensorsForDevice {
        device_id: DeviceId,
        reply: oneshot::Sender<Result<Vec<Sensor>, StateError>>,
    },

    // Sensors
    CreateSensor {
        device_id: DeviceId,
        key: String,
        sensor_name: Option<String>,
        metric_id: MetricId,
        metadata_tags: Option<HashMap<String, String>>,
        reply: oneshot::Sender<Result<Sensor, StateError>>,
    },
    GetSensor {
        id: SensorId,
        reply: oneshot::Sender<Result<Sensor, StateError>>,
    },
    UpdateSensor {
        id: SensorId,
        key: String,
        sensor_name: Option<String>,
        metric_id: MetricId,
        metadata_tags: Option<HashMap<String, String>>,
        reply: oneshot::Sender<Result<Sensor, StateError>>,
    },
    DeleteSensor {
        id: SensorId,
        reply: oneshot::Sender<Result<(), StateError>>,
    },

    // Existing async ingest commands
    AnnounceDevice {
        device_address: String,
        friendly_name: String,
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

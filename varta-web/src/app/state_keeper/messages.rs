use std::collections::HashMap;

use tokio::sync::oneshot;
use varta_domain::error::DomainError;
use varta_domain::models::device::DeviceAggregate;
use varta_domain::models::device_type::{CreateDeviceType, DeviceType, DeviceTypeId, SensorKey};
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
    RegisterDeviceType {
        device_type: CreateDeviceType,
        reply: oneshot::Sender<Result<DeviceType, StateError>>,
    },
    RegisterDevice {
        device_type_id: DeviceTypeId,
        device_name: String,
        metadata_tags: HashMap<String, String>,
        reply: oneshot::Sender<Result<DeviceAggregate, StateError>>,
    },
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

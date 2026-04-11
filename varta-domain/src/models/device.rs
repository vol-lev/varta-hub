use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::AsWritable;
use super::device_type::{DeviceTypeId, SensorKey};
use super::metadata::Metadata;
use super::sensor::{Sensor, SensorId};

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, From))]
pub struct DeviceId(i64);

#[nutype(derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    Display,
    From,
    AsRef,
    Deref
))]
pub struct DeviceAddress(String);

#[nutype(derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    Display,
    From,
    AsRef,
    Deref
))]
pub struct DeviceName(String);

/// Physical hardware device - container for sensors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    id: DeviceId,
    name: DeviceName,
    device_type_id: Option<DeviceTypeId>,
    device_address: Option<DeviceAddress>,
    is_active: bool,
    metadata: Metadata,
}

impl Device {
    pub fn new(
        id: DeviceId,
        name: DeviceName,
        device_type_id: Option<DeviceTypeId>,
        device_address: Option<DeviceAddress>,
        is_active: bool,
        metadata: Metadata,
    ) -> Self {
        Self {
            id,
            name,
            device_type_id,
            device_address,
            is_active,
            metadata,
        }
    }

    pub fn id(&self) -> DeviceId {
        self.id
    }

    pub fn name(&self) -> &DeviceName {
        &self.name
    }

    pub fn device_type_id(&self) -> Option<DeviceTypeId> {
        self.device_type_id
    }

    pub fn device_address(&self) -> Option<&DeviceAddress> {
        self.device_address.as_ref()
    }

    pub fn is_active(&self) -> bool {
        self.is_active
    }

    pub fn metadata(&self) -> &Metadata {
        &self.metadata
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDevice {
    pub name: DeviceName,
    pub device_type_id: Option<DeviceTypeId>,
    pub device_address: Option<DeviceAddress>,
    pub is_active: bool,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDevice {
    pub id: DeviceId,
    pub name: DeviceName,
    pub device_type_id: Option<DeviceTypeId>,
    pub device_address: Option<DeviceAddress>,
    pub is_active: bool,
    pub metadata: Metadata,
}

/// Aggregate root: Device + its Sensors.
#[derive(Debug, Clone)]
pub struct DeviceAggregate {
    device: Device,
    sensors: Vec<Sensor>,
}

impl DeviceAggregate {
    pub fn new(device: Device, sensors: Vec<Sensor>) -> Self {
        Self { device, sensors }
    }

    pub fn device(&self) -> &Device {
        &self.device
    }

    pub fn sensors(&self) -> &Vec<Sensor> {
        &self.sensors
    }

    pub fn sensor_by_key(&self, key: &SensorKey) -> Option<&Sensor> {
        self.sensors.iter().find(|s| s.key() == key)
    }

    pub fn sensor_by_id(&self, id: SensorId) -> Option<&Sensor> {
        self.sensors.iter().find(|s| s.id() == id)
    }
}

impl AsWritable for Device {
    type Writable = UpdateDevice;
    fn as_writable(&self) -> UpdateDevice {
        UpdateDevice {
            id: self.id(),
            name: self.name.clone(),
            device_type_id: self.device_type_id(),
            device_address: self.device_address.clone(),
            is_active: self.is_active,
            metadata: self.metadata().clone(),
        }
    }
}

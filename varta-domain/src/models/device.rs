use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::AsWritable;
use super::device_type::{DeviceTypeId, SensorKey};
use super::metadata::Metadata;
use super::sensor::{Sensor, SensorId};

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct DeviceId(i64);

/// Physical hardware device - container for sensors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    id: DeviceId,
    name: String,
    device_type_id: Option<DeviceTypeId>,
    device_address: Option<String>,
    is_active: bool,
    metadata: Metadata,
}

impl Device {
    pub fn new(
        id: DeviceId,
        name: String,
        device_type_id: Option<DeviceTypeId>,
        device_address: Option<String>,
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

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn device_type_id(&self) -> Option<DeviceTypeId> {
        self.device_type_id
    }

    pub fn device_address(&self) -> Option<&str> {
        self.device_address.as_deref()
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
    pub name: String,
    pub device_type_id: Option<DeviceTypeId>,
    pub device_address: Option<String>,
    pub is_active: bool,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDevice {
    pub id: DeviceId,
    pub name: String,
    pub device_type_id: Option<DeviceTypeId>,
    pub device_address: Option<String>,
    pub is_active: bool,
    pub metadata: Metadata,
}

/// Aggregate root: Device + its Sensors. Enforces sensor membership invariants.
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
            name: self.name().to_string(),
            device_type_id: self.device_type_id(),
            device_address: self.device_address.clone(),
            is_active: self.is_active,
            metadata: self.metadata().clone(),
        }
    }
}

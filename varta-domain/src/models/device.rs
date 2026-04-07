use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::AsWritable;
use super::device_type::DeviceTypeId;
use super::metadata::Metadata;

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct DeviceId(i64);

/// Physical hardware device — container for sensors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: DeviceId,
    pub device_type_id: DeviceTypeId,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDevice {
    pub device_type_id: DeviceTypeId,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDevice {
    pub id: DeviceId,
    pub device_type_id: DeviceTypeId,
    pub metadata: Metadata,
}

impl AsWritable for Device {
    type Writable = UpdateDevice;
    fn as_writable(&self) -> UpdateDevice {
        UpdateDevice {
            id: self.id,
            device_type_id: self.device_type_id,
            metadata: self.metadata.clone(),
        }
    }
}

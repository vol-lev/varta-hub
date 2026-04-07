use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::AsWritable;
use super::metadata::Metadata;

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct DeviceTypeId(i64);

#[nutype(derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct DeviceTypeName(String);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceType {
    pub id: DeviceTypeId,
    pub name: DeviceTypeName,
    pub definition: Option<serde_json::Value>,
    pub base_metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDeviceType {
    pub name: DeviceTypeName,
    pub definition: Option<serde_json::Value>,
    pub base_metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDeviceType {
    pub id: DeviceTypeId,
    pub name: DeviceTypeName,
    pub definition: Option<serde_json::Value>,
    pub base_metadata: Option<Metadata>,
}

impl AsWritable for DeviceType {
    type Writable = UpdateDeviceType;
    fn as_writable(&self) -> UpdateDeviceType {
        UpdateDeviceType {
            id: self.id,
            name: self.name.clone(),
            definition: self.definition.clone(),
            base_metadata: self.base_metadata.clone(),
        }
    }
}

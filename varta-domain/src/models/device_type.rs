use std::collections::HashMap;

use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::AsWritable;
use super::metadata::Metadata;
use super::metric::Metric;

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct DeviceTypeId(i64);

#[nutype(derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct DeviceTypeName(String);

#[nutype(derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct SensorKey(String);

/// Blueprint for a single sensor within a device type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorDefinition {
    pub key: SensorKey,
    pub metric: Metric,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub tags: HashMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceType {
    pub id: DeviceTypeId,
    pub name: DeviceTypeName,
    #[serde(default)]
    pub definition: Vec<SensorDefinition>,
    pub base_metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDeviceType {
    pub name: DeviceTypeName,
    #[serde(default)]
    pub definition: Vec<SensorDefinition>,
    pub base_metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDeviceType {
    pub id: DeviceTypeId,
    pub name: DeviceTypeName,
    #[serde(default)]
    pub definition: Vec<SensorDefinition>,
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

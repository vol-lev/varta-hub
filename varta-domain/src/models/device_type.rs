use std::collections::HashMap;

use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::AsWritable;
use super::metadata::Metadata;
use super::metric::Metric;

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, From))]
pub struct DeviceTypeId(i64);

#[nutype(derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    From,
    AsRef,
    Deref
))]
pub struct DeviceTypeName(String);

#[nutype(derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    From,
    AsRef,
    Deref
))]
pub struct SensorKey(String);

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
pub struct Vendor(String);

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
pub struct ModelId(String);

/// Defines a single sensor within a device type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorDefinition {
    key: SensorKey,
    metric: Metric,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    tags: HashMap<String, String>,
}

impl SensorDefinition {
    pub fn new(key: SensorKey, metric: Metric, tags: HashMap<String, String>) -> Self {
        Self { key, metric, tags }
    }

    pub fn key(&self) -> &SensorKey {
        &self.key
    }

    pub fn metric(&self) -> &Metric {
        &self.metric
    }

    pub fn tags(&self) -> &HashMap<String, String> {
        &self.tags
    }
}

/// Represents a type of device, e.g. "Vendor X Water leak sensor".
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceType {
    id: DeviceTypeId,
    vendor: Vendor,
    name: DeviceTypeName,
    #[serde(default)]
    definition: Vec<SensorDefinition>,
    base_metadata: Option<Metadata>,
    model_id: Option<ModelId>,
}

impl DeviceType {
    pub fn new(
        id: DeviceTypeId,
        vendor: Vendor,
        name: DeviceTypeName,
        definition: Vec<SensorDefinition>,
        base_metadata: Option<Metadata>,
        model_id: Option<ModelId>,
    ) -> Self {
        Self {
            id,
            vendor,
            name,
            definition,
            base_metadata,
            model_id,
        }
    }

    pub fn id(&self) -> DeviceTypeId {
        self.id
    }

    pub fn vendor(&self) -> &Vendor {
        &self.vendor
    }

    pub fn name(&self) -> &DeviceTypeName {
        &self.name
    }

    pub fn definition(&self) -> &Vec<SensorDefinition> {
        &self.definition
    }

    pub fn base_metadata(&self) -> Option<&Metadata> {
        self.base_metadata.as_ref()
    }

    pub fn model_id(&self) -> Option<&ModelId> {
        self.model_id.as_ref()
    }

    pub fn validate(&self) -> crate::error::DomainResult<()> {
        use std::collections::HashSet;
        let mut seen = HashSet::new();
        for def in &self.definition {
            if !seen.insert(def.key()) {
                return Err(crate::error::DomainError::Validation(format!(
                    "duplicate sensor key '{}' in device type definition",
                    def.key().clone().into_inner()
                )));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDeviceType {
    pub vendor: Vendor,
    pub name: DeviceTypeName,
    #[serde(default)]
    pub definition: Vec<SensorDefinition>,
    pub base_metadata: Option<Metadata>,
    pub model_id: Option<ModelId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDeviceType {
    pub id: DeviceTypeId,
    pub vendor: Vendor,
    pub name: DeviceTypeName,
    #[serde(default)]
    pub definition: Vec<SensorDefinition>,
    pub base_metadata: Option<Metadata>,
    pub model_id: Option<ModelId>,
}

impl AsWritable for DeviceType {
    type Writable = UpdateDeviceType;
    fn as_writable(&self) -> UpdateDeviceType {
        UpdateDeviceType {
            id: self.id(),
            vendor: self.vendor.clone(),
            name: self.name().clone(),
            definition: self.definition().clone(),
            base_metadata: self.base_metadata().cloned(),
            model_id: self.model_id.clone(),
        }
    }
}

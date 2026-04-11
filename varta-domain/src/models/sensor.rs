use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::AsWritable;
use super::device::DeviceId;
use super::device_type::SensorKey;
use super::metadata::Metadata;
use super::metric::MetricId;

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, From))]
pub struct SensorId(i64);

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
pub struct SensorName(String);

/// Logical sensor - one metric on one device.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sensor {
    id: SensorId,
    device_id: DeviceId,
    key: SensorKey,
    sensor_name: Option<SensorName>,
    metric_id: MetricId,
    metadata: Option<Metadata>,
    effective_metadata: Metadata,
}

impl Sensor {
    pub fn new(
        id: SensorId,
        device_id: DeviceId,
        key: SensorKey,
        sensor_name: Option<SensorName>,
        metric_id: MetricId,
        metadata: Option<Metadata>,
        effective_metadata: Metadata,
    ) -> Self {
        Self {
            id,
            device_id,
            key,
            sensor_name,
            metric_id,
            metadata,
            effective_metadata,
        }
    }

    pub fn id(&self) -> SensorId {
        self.id
    }

    pub fn device_id(&self) -> DeviceId {
        self.device_id
    }

    pub fn key(&self) -> &SensorKey {
        &self.key
    }

    pub fn sensor_name(&self) -> Option<&SensorName> {
        self.sensor_name.as_ref()
    }

    pub fn metric_id(&self) -> MetricId {
        self.metric_id
    }

    pub fn metadata(&self) -> Option<&Metadata> {
        self.metadata.as_ref()
    }

    pub fn effective_metadata(&self) -> &Metadata {
        &self.effective_metadata
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSensor {
    pub device_id: DeviceId,
    pub key: SensorKey,
    pub sensor_name: Option<SensorName>,
    pub metric_id: MetricId,
    pub metadata: Option<Metadata>,
    pub effective_metadata: Metadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSensor {
    pub id: SensorId,
    pub device_id: DeviceId,
    pub key: SensorKey,
    pub sensor_name: Option<SensorName>,
    pub metric_id: MetricId,
    pub metadata: Option<Metadata>,
    pub effective_metadata: Metadata,
}

impl AsWritable for Sensor {
    type Writable = UpdateSensor;
    fn as_writable(&self) -> UpdateSensor {
        UpdateSensor {
            id: self.id(),
            device_id: self.device_id(),
            key: self.key().clone(),
            sensor_name: self.sensor_name.clone(),
            metric_id: self.metric_id(),
            metadata: self.metadata().cloned(),
            effective_metadata: self.effective_metadata().clone(),
        }
    }
}

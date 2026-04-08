use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::AsWritable;
use super::device::DeviceId;
use super::device_type::SensorKey;
use super::metadata::Metadata;
use super::metric::MetricId;

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct SensorId(i64);

/// Logical sensor — one metric on one device.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sensor {
    pub id: SensorId,
    pub device_id: DeviceId,
    pub key: SensorKey,
    pub metric_id: MetricId,
    pub metadata: Option<Metadata>,
    pub effective_metadata: Metadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSensor {
    pub device_id: DeviceId,
    pub key: SensorKey,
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
    pub metric_id: MetricId,
    pub metadata: Option<Metadata>,
    pub effective_metadata: Metadata,
}

impl AsWritable for Sensor {
    type Writable = UpdateSensor;
    fn as_writable(&self) -> UpdateSensor {
        UpdateSensor {
            id: self.id,
            device_id: self.device_id,
            key: self.key.clone(),
            metric_id: self.metric_id,
            metadata: self.metadata.clone(),
            effective_metadata: self.effective_metadata.clone(),
        }
    }
}

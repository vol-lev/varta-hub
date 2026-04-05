use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::device::DeviceId;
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
    pub metric_id: MetricId,
    pub metadata: Option<Metadata>,
    pub effective_metadata: Metadata,
}

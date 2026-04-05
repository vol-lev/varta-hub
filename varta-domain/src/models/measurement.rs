use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::measurement_type::MeasurementTypeId;
use super::metadata::Metadata;
use super::sensor::SensorId;
use super::value::ChannelValue;

/// A single normalized data point: one sensor's value at a given tick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Measurement {
    /// System tick timestamp (always first, matches DB column order).
    pub tick_ts: DateTime<Utc>,
    pub reading_ts: DateTime<Utc>,
    pub sensor_id: SensorId,
    pub metadata: Metadata,
    pub measurement_type_id: MeasurementTypeId,
    pub value: ChannelValue,
}

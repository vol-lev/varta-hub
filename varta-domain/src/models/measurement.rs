use serde::{Deserialize, Serialize};

use super::sensor::SensorId;
use super::tick::TickId;
use super::value::ChannelValue;

/// A single normalized data point: one channel's value at a given tick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Measurement {
    pub sensor_id: SensorId,
    pub channel: String,
    pub value: ChannelValue,
    pub tick_id: TickId,
}

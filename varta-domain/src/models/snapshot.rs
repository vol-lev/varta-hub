// use chrono::{DateTime, Utc};
// use serde::{Deserialize, Serialize};

// use super::sensor::SensorId;
// use super::value::ChannelValue;

// /// One sensor's value at a specific point in time.
// #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// #[serde(rename_all = "camelCase")]
// pub struct SensorSnapshot {
//     pub sensor_id: SensorId,
//     pub value: ChannelValue,
//     pub tick_ts: DateTime<Utc>,
// }

// /// Complete snapshot of all sensor values across the system at a given tick.
// #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// #[serde(rename_all = "camelCase")]
// pub struct SystemInstant {
//     pub tick_ts: DateTime<Utc>,
//     pub readings: Vec<SensorSnapshot>,
// }

// impl SystemInstant {
//     pub fn empty() -> Self {
//         Self {
//             tick_ts: DateTime::UNIX_EPOCH,
//             readings: Vec::new(),
//         }
//     }
// }

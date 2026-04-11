use chrono::{DateTime, Utc};

use crate::models::device::DeviceName;
use crate::models::device_type::SensorKey;
use crate::models::value::SensorValue;

#[derive(Debug, Clone)]
pub struct PulseReading {
    pub device_name: DeviceName,
    pub sensor_key: SensorKey,
    pub value: SensorValue,
    /// Time the MQTT message arrived
    pub ts: DateTime<Utc>,
}

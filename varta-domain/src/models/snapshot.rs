use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::sensor::SensorId;
use super::value::SensorValue;

/// One sensor's value at a specific point in time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorSnapshot {
    sensor_id: SensorId,
    value: SensorValue,
    tick_ts: DateTime<Utc>,
}

impl SensorSnapshot {
    pub fn new(sensor_id: SensorId, value: SensorValue, tick_ts: DateTime<Utc>) -> Self {
        Self {
            sensor_id,
            value,
            tick_ts,
        }
    }

    pub fn sensor_id(&self) -> SensorId {
        self.sensor_id
    }

    pub fn value(&self) -> &SensorValue {
        &self.value
    }

    pub fn tick_ts(&self) -> DateTime<Utc> {
        self.tick_ts
    }
}

/// Complete snapshot of all sensor values across the system at a given tick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInstant {
    tick_ts: DateTime<Utc>,
    readings: HashMap<SensorId, SensorSnapshot>,
}

impl SystemInstant {
    pub fn new(tick_ts: DateTime<Utc>, readings: HashMap<SensorId, SensorSnapshot>) -> Self {
        Self { tick_ts, readings }
    }

    pub fn now() -> Self {
        Self {
            tick_ts: Utc::now(),
            readings: HashMap::new(),
        }
    }

    pub fn tick_ts(&self) -> DateTime<Utc> {
        self.tick_ts
    }

    pub fn readings(&self) -> &HashMap<SensorId, SensorSnapshot> {
        &self.readings
    }

    pub fn update_reading(&mut self, snapshot: SensorSnapshot) {
        self.tick_ts = snapshot.tick_ts();
        self.readings.insert(snapshot.sensor_id(), snapshot);
    }

    pub fn purge_stale(&mut self, cutoff: DateTime<Utc>) {
        self.readings.retain(|_, s| s.tick_ts() >= cutoff);
    }
}

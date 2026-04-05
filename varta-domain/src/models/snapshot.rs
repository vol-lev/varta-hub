use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::measurement::Measurement;
use super::sensor::SensorId;
use super::tick::TickId;
use super::value::ChannelValue;

/// A single channel's latest value and the tick it was recorded at.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelState {
    pub value: ChannelValue,
    pub tick_id: TickId,
}

/// All channel states for one sensor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorState {
    pub sensor_id: SensorId,
    pub channels: HashMap<String, ChannelState>,
}

/// Complete snapshot of all channel values across all sensors at a given tick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInstant {
    pub tick_id: TickId,
    pub sensors: HashMap<SensorId, SensorState>,
}

impl SystemInstant {
    pub fn new(tick_id: TickId) -> Self {
        Self {
            tick_id,
            sensors: HashMap::new(),
        }
    }

    /// Apply a measurement, updating the relevant sensor/channel state.
    pub fn update(&mut self, m: &Measurement) {
        let sensor_state = self
            .sensors
            .entry(m.sensor_id.clone())
            .or_insert_with(|| SensorState {
                sensor_id: m.sensor_id.clone(),
                channels: HashMap::new(),
            });

        sensor_state.channels.insert(
            m.channel.clone(),
            ChannelState {
                value: m.value.clone(),
                tick_id: m.tick_id,
            },
        );

        if m.tick_id > self.tick_id {
            self.tick_id = m.tick_id;
        }
    }

    /// Look up a specific channel's state.
    pub fn get(&self, sensor_id: &SensorId, channel: &str) -> Option<&ChannelState> {
        self.sensors
            .get(sensor_id)
            .and_then(|s| s.channels.get(channel))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_and_get() {
        let sid = SensorId::new("s1").unwrap();
        let mut instant = SystemInstant::new(TickId::new(0));

        let m = Measurement {
            sensor_id: sid.clone(),
            channel: "temperature".into(),
            value: ChannelValue::Metric(21.5),
            tick_id: TickId::new(10),
        };

        instant.update(&m);

        let state = instant.get(&sid, "temperature").unwrap();
        assert_eq!(state.value.as_metric(), Some(21.5));
        assert_eq!(state.tick_id, TickId::new(10));
        assert_eq!(instant.tick_id, TickId::new(10));
    }

    #[test]
    fn get_missing_returns_none() {
        let instant = SystemInstant::new(TickId::default());
        let sid = SensorId::new("nope").unwrap();
        assert!(instant.get(&sid, "x").is_none());
    }
}

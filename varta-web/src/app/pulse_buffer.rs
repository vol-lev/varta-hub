use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use parking_lot::Mutex;
use varta_domain::models::device::DeviceName;
use varta_domain::models::device_type::SensorKey;
use varta_domain::models::pulse::PulseReading;
use varta_domain::models::value::SensorValue;

/// Shared buffer between the telemetry hot path (stash) and the pulse service (drain).
/// Last-write-wins per (device, key) — aggregates sensors into one value per tick.
#[derive(Clone)]
pub struct PulseBuffer {
    /// (DeviceName, SensorKey) -> (SensorValue, reading_ts)
    #[allow(clippy::type_complexity)]
    // I understand it looks weird, but don't want to add 2 more structs for private usage
    inner: Arc<Mutex<HashMap<(DeviceName, SensorKey), (SensorValue, DateTime<Utc>)>>>,
}

impl PulseBuffer {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn stash(
        &self,
        device: DeviceName,
        key: SensorKey,
        value: SensorValue,
        reading_ts: DateTime<Utc>,
    ) {
        self.inner.lock().insert((device, key), (value, reading_ts));
    }

    /// Atomically swaps the buffer out and maps it to PulseReadings.
    pub fn drain(&self) -> Vec<PulseReading> {
        let map = std::mem::take(&mut *self.inner.lock());
        map.into_iter()
            .map(
                |((device_name, sensor_key), (value, reading_ts))| PulseReading {
                    device_name,
                    sensor_key,
                    value,
                    ts: reading_ts,
                },
            )
            .collect()
    }

    pub fn len(&self) -> usize {
        self.inner.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.lock().is_empty()
    }
}

impl Default for PulseBuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(s: &str) -> DeviceName {
        DeviceName::from(s)
    }

    fn key(s: &str) -> SensorKey {
        SensorKey::new(s.to_string())
    }

    fn val(n: f64) -> SensorValue {
        SensorValue::Metric(n)
    }

    fn ts() -> DateTime<Utc> {
        Utc::now()
    }

    #[test]
    fn stash_same_key_keeps_latest() {
        let buf = PulseBuffer::new();
        let t1 = ts();
        let t2 = ts();
        buf.stash(dev("d"), key("bat"), val(10.0), t1);
        buf.stash(dev("d"), key("bat"), val(20.0), t2);
        let drained = buf.drain();
        assert_eq!(drained.len(), 1);
        assert_eq!(drained[0].value, SensorValue::Metric(20.0));
        assert_eq!(drained[0].ts, t2);
    }

    #[test]
    fn drain_empties_buffer() {
        let buf = PulseBuffer::new();
        buf.stash(dev("d"), key("bat"), val(1.0), ts());
        let _ = buf.drain();
        assert!(buf.drain().is_empty());
    }

    #[test]
    fn stash_distinct_keys_preserved() {
        let buf = PulseBuffer::new();
        buf.stash(dev("d"), key("bat"), val(1.0), ts());
        buf.stash(dev("d"), key("temp"), val(2.0), ts());
        assert_eq!(buf.drain().len(), 2);
    }

    #[test]
    fn len_reflects_unique_keys() {
        let buf = PulseBuffer::new();
        buf.stash(dev("d"), key("bat"), val(1.0), ts());
        buf.stash(dev("d"), key("bat"), val(2.0), ts());
        buf.stash(dev("d"), key("temp"), val(3.0), ts());
        assert_eq!(buf.len(), 2);
    }
}

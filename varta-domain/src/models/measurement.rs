use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::device::{DeviceId, DeviceName};
use super::measurement_type::MeasurementTypeId;
use super::metadata::Metadata;
use super::sensor::{SensorId, SensorName};
use super::value::SensorValue;

/// A single normalized data point: one sensor's value at a given tick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Measurement {
    tick_ts: DateTime<Utc>,
    reading_ts: DateTime<Utc>,
    sensor_id: SensorId,
    metadata: Metadata,
    measurement_type_id: MeasurementTypeId,
    value: SensorValue,
}

impl Measurement {
    pub fn new(
        tick_ts: DateTime<Utc>,
        reading_ts: DateTime<Utc>,
        sensor_id: SensorId,
        metadata: Metadata,
        measurement_type_id: MeasurementTypeId,
        value: SensorValue,
    ) -> Self {
        Self {
            tick_ts,
            reading_ts,
            sensor_id,
            metadata,
            measurement_type_id,
            value,
        }
    }

    pub fn tick_ts(&self) -> DateTime<Utc> {
        self.tick_ts
    }

    pub fn reading_ts(&self) -> DateTime<Utc> {
        self.reading_ts
    }

    pub fn sensor_id(&self) -> SensorId {
        self.sensor_id
    }

    pub fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    pub fn measurement_type_id(&self) -> MeasurementTypeId {
        self.measurement_type_id
    }

    pub fn value(&self) -> &SensorValue {
        &self.value
    }
}

/// Enriched read model returned by the measurements query endpoint.
#[derive(Debug, Clone)]
pub struct MeasurementDetail {
    pub tick_ts: DateTime<Utc>,
    pub reading_ts: DateTime<Utc>,
    pub sensor_id: SensorId,
    pub sensor_name: Option<SensorName>,
    pub device_name: DeviceName,
    pub metric: String,
    pub unit: Option<String>,
    pub tags: HashMap<String, String>,
    pub value: SensorValue,
}

#[derive(Debug, Clone)]
pub struct TelemetryFilter {
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    pub device_id: Option<DeviceId>,
    pub device_name: Option<DeviceName>,
    pub sensor_id: Option<SensorId>,
    pub sensor_name: Option<SensorName>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMeasurement {
    pub tick_ts: DateTime<Utc>,
    pub reading_ts: DateTime<Utc>,
    pub sensor_id: SensorId,
    pub metadata: Metadata,
    pub measurement_type_id: MeasurementTypeId,
    pub value: SensorValue,
}

use std::collections::HashMap;

use chrono::{DateTime, TimeZone, Utc};
use varta_domain::error::{DomainError, DomainResult};
use varta_domain::models::device::{Device, DeviceAddress, DeviceId, DeviceName};
use varta_domain::models::device_type::{
    DeviceType, DeviceTypeId, DeviceTypeName, ModelId, SensorDefinition, SensorKey, Vendor,
};
use varta_domain::models::measurement::{Measurement, MeasurementDetail};
use varta_domain::models::measurement_type::MeasurementTypeId;
use varta_domain::models::metadata::{MetaValueId, Metadata};
use varta_domain::models::metric::{Metric, MetricId, MetricName};
use varta_domain::models::sensor::{Sensor, SensorId, SensorName};
use varta_domain::models::unit::UnitId;
use varta_domain::models::value::SensorValue;

#[derive(sqlx::FromRow)]
pub(crate) struct DeviceRow {
    pub id: i64,
    pub name: String,
    pub device_type_id: Option<i64>,
    pub device_address: Option<String>,
    pub is_active: i64,
    pub meta_id: i64,
    pub meta_data: String,
}

impl DeviceRow {
    pub fn into_domain(self) -> DomainResult<Device> {
        let tags: HashMap<String, String> = serde_json::from_str(&self.meta_data)
            .map_err(|e| DomainError::Internal(Box::new(e)))?;
        Ok(Device::new(
            DeviceId::new(self.id),
            DeviceName::new(self.name),
            self.device_type_id.map(DeviceTypeId::from),
            self.device_address.map(DeviceAddress::from),
            self.is_active != 0,
            Metadata::new(MetaValueId::new(self.meta_id), tags),
        ))
    }
}

pub(crate) struct DeviceTypeRow {
    pub id: i64,
    pub vendor: String,
    pub name: String,
    pub definition: Option<String>,
    pub model_id: Option<String>,
    pub meta_id: Option<i64>,
    pub meta_data: Option<String>,
}

impl DeviceTypeRow {
    pub fn into_domain(self) -> DomainResult<DeviceType> {
        let definition: Vec<SensorDefinition> = match self.definition {
            Some(s) => serde_json::from_str(&s).map_err(|e| DomainError::Internal(Box::new(e)))?,
            None => vec![],
        };

        let base_metadata = match (self.meta_id, self.meta_data) {
            (Some(id), Some(data)) => {
                let tags: HashMap<String, String> =
                    serde_json::from_str(&data).map_err(|e| DomainError::Internal(Box::new(e)))?;
                Some(Metadata::new(MetaValueId::new(id), tags))
            }
            _ => None,
        };

        Ok(DeviceType::new(
            DeviceTypeId::new(self.id),
            Vendor::new(self.vendor),
            DeviceTypeName::new(self.name),
            definition,
            base_metadata,
            self.model_id.map(ModelId::new),
        ))
    }
}

pub(crate) struct SensorRow {
    pub id: i64,
    pub device_id: i64,
    pub key: String,
    pub sensor_name: Option<String>,
    pub metric_id: i64,
    pub sensor_meta_id: Option<i64>,
    pub sensor_meta_data: Option<String>,
    pub eff_meta_id: i64,
    pub eff_meta_data: String,
}

impl SensorRow {
    pub fn into_domain(self) -> DomainResult<Sensor> {
        let metadata = match (self.sensor_meta_id, self.sensor_meta_data) {
            (Some(id), Some(data)) => {
                let tags: HashMap<String, String> =
                    serde_json::from_str(&data).map_err(|e| DomainError::Internal(Box::new(e)))?;
                Some(Metadata::new(MetaValueId::new(id), tags))
            }
            _ => None,
        };

        let eff_tags: HashMap<String, String> = serde_json::from_str(&self.eff_meta_data)
            .map_err(|e| DomainError::Internal(Box::new(e)))?;

        Ok(Sensor::new(
            SensorId::new(self.id),
            DeviceId::new(self.device_id),
            SensorKey::new(self.key),
            self.sensor_name.map(SensorName::new),
            MetricId::new(self.metric_id),
            metadata,
            Metadata::new(MetaValueId::new(self.eff_meta_id), eff_tags),
        ))
    }
}

pub(crate) struct MetricRow {
    pub id: i64,
    pub name: String,
    pub unit_id: Option<i64>,
    pub measurement_type_id: i64,
    pub meta_id: Option<i64>,
    pub meta_data: Option<String>,
}

impl MetricRow {
    pub fn into_domain(self) -> DomainResult<Metric> {
        let metadata = match (self.meta_id, self.meta_data) {
            (Some(id), Some(data)) => {
                let tags: HashMap<String, String> =
                    serde_json::from_str(&data).map_err(|e| DomainError::Internal(Box::new(e)))?;
                Some(Metadata::new(MetaValueId::new(id), tags))
            }
            _ => None,
        };

        Ok(Metric::new(
            MetricId::new(self.id),
            MetricName::new(self.name),
            self.unit_id.map(UnitId::new),
            MeasurementTypeId::try_from(self.measurement_type_id)?,
            metadata,
        ))
    }
}

pub(crate) struct MeasurementRow {
    pub tick_ts: i64,
    pub reading_ts: i64,
    pub sensor_id: i64,
    pub measurement_type_id: i64,
    pub meta_id: i64,
    pub meta_data: String,
    pub val_int: Option<f64>,
    pub val_bool: Option<i64>,
    pub val_str: Option<String>,
    pub val_vec: Option<String>,
}

impl MeasurementRow {
    pub fn into_domain(self) -> DomainResult<Measurement> {
        let tags: HashMap<String, String> = serde_json::from_str(&self.meta_data)
            .map_err(|e| DomainError::Internal(Box::new(e)))?;

        let value = extract_sensor_value(self.val_int, self.val_bool, self.val_str, self.val_vec)?;

        Ok(Measurement::new(
            from_ts(self.tick_ts),
            from_ts(self.reading_ts),
            SensorId::new(self.sensor_id),
            Metadata::new(MetaValueId::new(self.meta_id), tags),
            MeasurementTypeId::try_from(self.measurement_type_id)?,
            value,
        ))
    }
}

pub(crate) struct MeasurementDetailRow {
    pub tick_ts: i64,
    pub reading_ts: i64,
    pub sensor_id: i64,
    pub sensor_name: Option<String>,
    #[allow(dead_code)] // read positionally by sqlx query_as!, not used in into_domain
    pub device_id: i64,
    pub device_name: String,
    pub metric_name: String,
    pub unit_symbol: Option<String>,
    pub tags_json: Option<String>,
    pub val_int: Option<f64>,
    pub val_bool: Option<i64>,
    pub val_str: Option<String>,
    pub val_vec: Option<String>,
}

impl MeasurementDetailRow {
    pub fn into_domain(self) -> DomainResult<MeasurementDetail> {
        let tags: HashMap<String, String> = match self.tags_json {
            Some(ref s) => {
                serde_json::from_str(s).map_err(|e| DomainError::Internal(Box::new(e)))?
            }
            None => HashMap::new(),
        };
        let value = extract_sensor_value(self.val_int, self.val_bool, self.val_str, self.val_vec)?;
        Ok(MeasurementDetail {
            tick_ts: from_ts(self.tick_ts),
            reading_ts: from_ts(self.reading_ts),
            sensor_id: SensorId::new(self.sensor_id),
            sensor_name: self.sensor_name.map(SensorName::new),
            device_name: DeviceName::new(self.device_name),
            metric: self.metric_name,
            unit: self.unit_symbol,
            tags,
            value,
        })
    }
}

pub(crate) struct MetadataRow {
    pub id: i64,
    pub data: String,
}

pub(crate) struct SnapshotRow {
    pub tick_ts: i64,
    pub data: String,
}

pub(crate) fn from_ts(ts: i64) -> DateTime<Utc> {
    Utc.timestamp_millis_opt(ts)
        .single()
        .unwrap_or(DateTime::UNIX_EPOCH)
}

pub(crate) fn sensor_value_columns(
    value: &SensorValue,
) -> (Option<f64>, Option<i64>, Option<String>, Option<String>) {
    match value {
        SensorValue::Metric(v) => (Some(*v), None, None, None),
        SensorValue::Indicator(v) => (None, Some(if *v { 1 } else { 0 }), None, None),
        SensorValue::Status(v) => (None, None, Some(v.clone()), None),
        SensorValue::Vector(v) => (
            None,
            None,
            None,
            Some(serde_json::to_string(v).unwrap_or_default()),
        ),
    }
}

fn extract_sensor_value(
    val_int: Option<f64>,
    val_bool: Option<i64>,
    val_str: Option<String>,
    val_vec: Option<String>,
) -> DomainResult<SensorValue> {
    if let Some(v) = val_int {
        Ok(SensorValue::Metric(v))
    } else if let Some(v) = val_bool {
        Ok(SensorValue::Indicator(v != 0))
    } else if let Some(v) = val_str {
        Ok(SensorValue::Status(v))
    } else if let Some(v) = val_vec {
        let vec: Vec<f64> =
            serde_json::from_str(&v).map_err(|e| DomainError::Internal(Box::new(e)))?;
        Ok(SensorValue::Vector(vec))
    } else {
        Err(DomainError::Internal(Box::new(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "measurement has no value columns set",
        ))))
    }
}

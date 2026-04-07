use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::AsWritable;
use super::measurement_type::MeasurementTypeId;
use super::metadata::Metadata;

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct MetricId(i64);

#[nutype(derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct MetricName(String);

#[nutype(derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, AsRef))]
pub struct UnitKey(String);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metric {
    pub id: MetricId,
    pub name: MetricName,
    pub unit: UnitKey,
    pub measurement_type_id: MeasurementTypeId,
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMetric {
    pub name: MetricName,
    pub unit: UnitKey,
    pub measurement_type_id: MeasurementTypeId,
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMetric {
    pub id: MetricId,
    pub name: MetricName,
    pub unit: UnitKey,
    pub measurement_type_id: MeasurementTypeId,
    pub metadata: Option<Metadata>,
}

impl AsWritable for Metric {
    type Writable = UpdateMetric;
    fn as_writable(&self) -> UpdateMetric {
        UpdateMetric {
            id: self.id,
            name: self.name.clone(),
            unit: self.unit.clone(),
            measurement_type_id: self.measurement_type_id,
            metadata: self.metadata.clone(),
        }
    }
}

use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::AsWritable;
use super::measurement_type::MeasurementTypeId;
use super::metadata::Metadata;
use super::unit::UnitId;

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct MetricId(i64);

#[nutype(derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    From,
    AsRef,
    Deref
))]
pub struct MetricName(String);

#[nutype(derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    From,
    AsRef,
    Deref
))]
pub struct UnitKey(String);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metric {
    id: MetricId,
    name: MetricName,
    unit_id: Option<UnitId>,
    measurement_type_id: MeasurementTypeId,
    metadata: Option<Metadata>,
}

impl Metric {
    pub fn new(
        id: MetricId,
        name: MetricName,
        unit_id: Option<UnitId>,
        measurement_type_id: MeasurementTypeId,
        metadata: Option<Metadata>,
    ) -> Self {
        Self {
            id,
            name,
            unit_id,
            measurement_type_id,
            metadata,
        }
    }

    pub fn id(&self) -> MetricId {
        self.id
    }

    pub fn name(&self) -> &MetricName {
        &self.name
    }

    pub fn unit_id(&self) -> Option<UnitId> {
        self.unit_id
    }

    pub fn measurement_type_id(&self) -> MeasurementTypeId {
        self.measurement_type_id
    }

    pub fn metadata(&self) -> Option<&Metadata> {
        self.metadata.as_ref()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMetric {
    pub name: MetricName,
    pub unit_id: Option<UnitId>,
    pub measurement_type_id: MeasurementTypeId,
    pub metadata: Option<Metadata>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateMetric {
    pub id: MetricId,
    pub name: MetricName,
    pub unit_id: Option<UnitId>,
    pub measurement_type_id: MeasurementTypeId,
    pub metadata: Option<Metadata>,
}

impl AsWritable for Metric {
    type Writable = UpdateMetric;
    fn as_writable(&self) -> UpdateMetric {
        UpdateMetric {
            id: self.id(),
            name: self.name().clone(),
            unit_id: self.unit_id(),
            measurement_type_id: self.measurement_type_id(),
            metadata: self.metadata().cloned(),
        }
    }
}

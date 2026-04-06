use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::measurement_type::MeasurementTypeId;
use super::metadata::Metadata;

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct MetricId(i64);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metric {
    pub id: MetricId,
    pub name: String,
    /// FK to cfg_units.unit
    pub unit: String,
    /// FK to cfg_measurement_types
    pub measurement_type_id: MeasurementTypeId,
    pub metadata: Option<Metadata>,
}

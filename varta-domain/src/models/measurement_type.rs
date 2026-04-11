use serde::{Deserialize, Serialize};

use crate::error::DomainError;

#[repr(i64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MeasurementTypeId {
    Metric = 0,
    Indicator = 1,
    Status = 2,
    Vector = 3,
    Identity = 4,
    DateTime = 5,
    Duration = 6,
}

impl From<MeasurementTypeId> for i64 {
    fn from(value: MeasurementTypeId) -> Self {
        value as i64
    }
}

impl TryFrom<i64> for MeasurementTypeId {
    type Error = DomainError;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(MeasurementTypeId::Metric),
            1 => Ok(MeasurementTypeId::Indicator),
            2 => Ok(MeasurementTypeId::Status),
            3 => Ok(MeasurementTypeId::Vector),
            4 => Ok(MeasurementTypeId::Identity),
            5 => Ok(MeasurementTypeId::DateTime),
            6 => Ok(MeasurementTypeId::Duration),
            _ => Err(DomainError::Validation(format!(
                "unable to convert {value} to MeasurementTypeId"
            ))),
        }
    }
}

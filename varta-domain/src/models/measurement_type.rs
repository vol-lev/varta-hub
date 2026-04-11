use serde::{Deserialize, Serialize};

use crate::error::DomainError;

#[repr(i64)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MeasurementTypeId {
    Metric = 0,
    Indicator = 1,
    Flag = 2,
    Status = 3,
    Vector = 4,
    Identity = 5,
    DateTime = 6,
    Duration = 7,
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
            2 => Ok(MeasurementTypeId::Flag),
            3 => Ok(MeasurementTypeId::Status),
            4 => Ok(MeasurementTypeId::Vector),
            5 => Ok(MeasurementTypeId::Identity),
            6 => Ok(MeasurementTypeId::DateTime),
            7 => Ok(MeasurementTypeId::Duration),
            _ => Err(DomainError::Validation(format!(
                "unable to convert {value} to MeasurementTypeId"
            ))),
        }
    }
}

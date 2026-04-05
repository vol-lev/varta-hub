use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{DomainError, DomainResult};

use super::sensor::SensorId;

/// Validated device identifier (non-empty string).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DeviceId(String);

impl DeviceId {
    pub fn new(id: impl Into<String>) -> DomainResult<Self> {
        let id = id.into();
        if id.is_empty() {
            return Err(DomainError::Validation("DeviceId cannot be empty".into()));
        }
        Ok(Self(id))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Physical hardware device — container for sensors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub id: DeviceId,
    pub friendly_name: String,
    pub sensor_ids: Vec<SensorId>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_id_empty_rejected() {
        assert!(DeviceId::new("").is_err());
    }

    #[test]
    fn device_id_valid() {
        let id = DeviceId::new("slzb-06").unwrap();
        assert_eq!(id.as_str(), "slzb-06");
    }
}

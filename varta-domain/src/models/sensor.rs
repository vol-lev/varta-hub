use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{DomainError, DomainResult};

use super::channel::{ChannelDef, UnknownChannelBehavior};

/// Validated sensor identifier (non-empty string).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SensorId(String);

impl SensorId {
    pub fn new(id: impl Into<String>) -> DomainResult<Self> {
        let id = id.into();
        if id.is_empty() {
            return Err(DomainError::Validation("SensorId cannot be empty".into()));
        }
        Ok(Self(id))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SensorId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Configuration for a logical sensor (container of channels).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorConfig {
    pub id: SensorId,
    pub topic: String,
    #[serde(default)]
    pub on_unknown_channel: UnknownChannelBehavior,
    pub channels: Vec<ChannelDef>,
    pub display_name: Option<String>,
    #[serde(default)]
    pub tags: HashMap<String, String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

impl SensorConfig {
    /// Validates internal consistency: no duplicate channel names, no empty paths.
    pub fn validate(&self) -> DomainResult<()> {
        let mut seen = std::collections::HashSet::new();
        for ch in &self.channels {
            if !seen.insert(&ch.name) {
                return Err(DomainError::Validation(format!(
                    "duplicate channel name '{}' in sensor '{}'",
                    ch.name, self.id
                )));
            }
            if ch.path.is_empty() {
                return Err(DomainError::Validation(format!(
                    "empty path for channel '{}' in sensor '{}'",
                    ch.name, self.id
                )));
            }
        }
        Ok(())
    }

    /// Look up a channel definition by name.
    pub fn channel(&self, name: &str) -> Option<&ChannelDef> {
        self.channels.iter().find(|c| c.name == name)
    }
}

/// Top-level container for all sensor configurations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SensorConfigSet {
    pub sensors: Vec<SensorConfig>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::value::ValueType;

    fn make_channel(name: &str, path: &str) -> ChannelDef {
        ChannelDef {
            name: name.into(),
            value_type: ValueType::Metric,
            path: path.into(),
            unit: None,
            possible_values: vec![],
            unknown_behavior: Default::default(),
        }
    }

    fn make_config(channels: Vec<ChannelDef>) -> SensorConfig {
        SensorConfig {
            id: SensorId::new("test-sensor").unwrap(),
            topic: "zigbee2mqtt/test".into(),
            on_unknown_channel: Default::default(),
            channels,
            display_name: None,
            tags: HashMap::new(),
            enabled: true,
        }
    }

    #[test]
    fn sensor_id_empty_rejected() {
        assert!(SensorId::new("").is_err());
    }

    #[test]
    fn sensor_id_valid() {
        let id = SensorId::new("temp-01").unwrap();
        assert_eq!(id.as_str(), "temp-01");
        assert_eq!(id.to_string(), "temp-01");
    }

    #[test]
    fn validate_ok() {
        let cfg = make_config(vec![
            make_channel("temperature", "$.temperature"),
            make_channel("humidity", "$.humidity"),
        ]);
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn validate_duplicate_channel() {
        let cfg = make_config(vec![
            make_channel("temperature", "$.temperature"),
            make_channel("temperature", "$.temp2"),
        ]);
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn validate_empty_path() {
        let cfg = make_config(vec![make_channel("temperature", "")]);
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn channel_lookup() {
        let cfg = make_config(vec![
            make_channel("temperature", "$.temperature"),
            make_channel("humidity", "$.humidity"),
        ]);
        assert!(cfg.channel("temperature").is_some());
        assert!(cfg.channel("missing").is_none());
    }
}

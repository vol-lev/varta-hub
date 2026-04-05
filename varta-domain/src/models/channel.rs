use serde::{Deserialize, Serialize};

use super::value::{Unit, ValueType};

/// How to handle a value that doesn't match the channel's expected set.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnknownValueBehavior {
    Accept,
    Ignore,
    #[default]
    Reject,
}

/// How to handle an incoming channel name not defined in the sensor config.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnknownChannelBehavior {
    Accept,
    Ignore,
    #[default]
    Reject,
}

/// Definition of a single typed data stream within a sensor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelDef {
    pub name: String,
    pub value_type: ValueType,
    /// JSONPath expression for extracting the value from MQTT payload.
    pub path: String,
    pub unit: Option<Unit>,
    /// For Status channels: the known set of valid values.
    #[serde(default)]
    pub possible_values: Vec<String>,
    #[serde(default)]
    pub unknown_behavior: UnknownValueBehavior,
}

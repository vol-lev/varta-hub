use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum SensorValue {
    Metric(f64),
    Indicator(bool),
    Status(String),
    Vector(Vec<f64>),
}

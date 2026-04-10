use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Expose {
    pub access: Option<u8>,
    pub description: Option<String>,
    pub label: Option<String>,
    pub name: Option<String>,
    pub property: Option<String>,
    #[serde(rename = "type")]
    pub expose_type: Option<String>,
    pub category: Option<String>,
    pub unit: Option<String>,
    pub value_min: Option<f64>,
    pub value_max: Option<f64>,
    pub value_step: Option<f64>,
    pub value_on: Option<serde_json::Value>,
    pub value_off: Option<serde_json::Value>,
    pub values: Option<Vec<String>>,
}

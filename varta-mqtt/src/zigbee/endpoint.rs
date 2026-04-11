use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Endpoint {
    pub bindings: Vec<Binding>,
    pub clusters: Clusters,
    pub configured_reportings: Vec<Reporting>,
    pub scenes: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Clusters {
    pub input: Vec<String>,
    pub output: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Binding {
    pub cluster: String,
    pub target: Option<BindingTarget>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct BindingTarget {
    pub endpoint: u8,
    pub ieee_address: String,
    #[serde(rename = "type")]
    pub target_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct Reporting {
    pub attribute: String,
    pub cluster: String,
    pub maximum_report_interval: u64,
    pub minimum_report_interval: u64,
    pub reportable_change: u64,
}

use serde::{Deserialize, Serialize};

use super::expose::Expose;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct DeviceDefinition {
    pub description: String,
    pub model: String,
    pub vendor: String,
    pub version: String,
    pub source: String,
    pub supports_ota: bool,
    pub exposes: Vec<Expose>,
    pub options: Vec<Expose>,
}

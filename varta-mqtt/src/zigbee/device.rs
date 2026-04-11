use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::definition::DeviceDefinition;
use super::endpoint::Endpoint;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ZigbeeDevice {
    pub disabled: bool,
    pub friendly_name: String,
    pub ieee_address: String,
    pub interview_completed: bool,
    pub interview_state: String,
    pub interviewing: bool,
    pub network_address: u64,
    pub supported: bool,
    #[serde(rename = "type")]
    pub device_type: String,
    pub date_code: Option<String>,
    pub definition: Option<DeviceDefinition>,
    pub manufacturer: Option<String>,
    pub model_id: Option<String>,
    pub power_source: Option<String>,
    pub software_build_id: Option<String>,
    pub endpoints: HashMap<String, Endpoint>,
}

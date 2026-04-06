use nutype::nutype;
use serde::{Deserialize, Serialize};

use super::metadata::Metadata;

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct DeviceTypeId(i64);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceType {
    pub id: DeviceTypeId,
    pub name: String,
    pub definition: Option<serde_json::Value>,
    pub base_metadata: Option<Metadata>,
}

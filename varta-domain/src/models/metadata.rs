use std::collections::HashMap;

use nutype::nutype;
use serde::{Deserialize, Serialize};

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct MetaValueId(i64);

/// Immutable metadata — a set of key-value tags.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    pub id: MetaValueId,
    pub tags: HashMap<String, String>,
}

use std::collections::HashMap;

use nutype::nutype;
use serde::{Deserialize, Serialize};

#[nutype(derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize))]
pub struct MetaValueId(i64);

/// Immutable metadata — a set of key-value tags.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Metadata {
    id: MetaValueId,
    tags: HashMap<String, String>,
}

impl Metadata {
    pub fn new(id: MetaValueId, tags: HashMap<String, String>) -> Self {
        Metadata { id, tags }
    }

    pub fn id(&self) -> MetaValueId {
        self.id
    }

    pub fn tags(&self) -> &HashMap<String, String> {
        &self.tags
    }
}

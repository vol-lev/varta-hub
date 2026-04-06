use std::collections::HashMap;

use async_trait::async_trait;

use crate::error::DomainResult;
use crate::models::metadata::{MetaValueId, Metadata};

#[async_trait]
pub trait MetadataRepository: Send + Sync {
    async fn get_by_id(&self, id: MetaValueId) -> DomainResult<Metadata>;
    /// Hash tags, INSERT OR IGNORE, return existing or new row.
    async fn upsert(&self, tags: &HashMap<String, String>) -> DomainResult<Metadata>;
}

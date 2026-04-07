use std::collections::HashMap;

use async_trait::async_trait;

use crate::error::DomainResult;
use crate::models::metadata::{MetaValueId, Metadata};

#[async_trait]
pub trait MetadataRepository: Send + Sync {
    async fn get_by_id(&self, id: MetaValueId) -> DomainResult<Metadata>;
    async fn upsert(&self, tags: &HashMap<String, String>) -> DomainResult<Metadata>;
}

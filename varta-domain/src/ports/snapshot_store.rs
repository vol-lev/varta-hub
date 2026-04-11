use async_trait::async_trait;

use crate::error::DomainResult;
use crate::models::snapshot::SystemInstant;

#[async_trait]
pub trait SnapshotStore: Send + Sync {
    async fn load(&self) -> DomainResult<SystemInstant>;
    async fn save(&self, instant: &SystemInstant) -> DomainResult<u64>;
}

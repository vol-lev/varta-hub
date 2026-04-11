use async_trait::async_trait;

use crate::error::DomainResult;
use crate::models::unit::{Unit, UnitId};

#[async_trait]
pub trait UnitRepository: Send + Sync {
    async fn get_all(&self) -> DomainResult<Vec<Unit>>;
    async fn get_by_id(&self, id: &UnitId) -> DomainResult<Unit>;
}

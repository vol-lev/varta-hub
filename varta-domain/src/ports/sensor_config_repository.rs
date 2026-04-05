use async_trait::async_trait;

use crate::error::DomainResult;
use crate::models::sensor::{SensorConfig, SensorId};

#[async_trait]
pub trait SensorConfigRepository: Send + Sync {
    async fn get_all(&self) -> DomainResult<Vec<SensorConfig>>;
    async fn get_by_id(&self, id: &SensorId) -> DomainResult<SensorConfig>;
    async fn create(&self, config: &SensorConfig) -> DomainResult<SensorConfig>;
    async fn update(&self, config: &SensorConfig) -> DomainResult<SensorConfig>;
    async fn delete(&self, id: &SensorId) -> DomainResult<u64>;
}

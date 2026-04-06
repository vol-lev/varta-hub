use async_trait::async_trait;

use crate::error::DomainResult;
use crate::models::device_type::{DeviceType, DeviceTypeId};

#[async_trait]
pub trait DeviceTypeRepository: Send + Sync {
    async fn get_all(&self) -> DomainResult<Vec<DeviceType>>;
    async fn get_by_id(&self, id: DeviceTypeId) -> DomainResult<DeviceType>;
    async fn create(&self, device_type: &DeviceType) -> DomainResult<DeviceType>;
    async fn delete(&self, id: DeviceTypeId) -> DomainResult<u64>;
}

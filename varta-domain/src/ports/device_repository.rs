use async_trait::async_trait;

use crate::error::DomainResult;
use crate::models::device::{CreateDevice, Device, DeviceAddress, DeviceId, UpdateDevice};

#[async_trait]
pub trait DeviceRepository: Send + Sync {
    async fn get_all(&self) -> DomainResult<Vec<Device>>;
    async fn get_by_id(&self, id: DeviceId) -> DomainResult<Device>;
    async fn get_by_device_address(
        &self,
        device_address: &DeviceAddress,
    ) -> DomainResult<Option<Device>>;
    async fn create(&self, input: &CreateDevice) -> DomainResult<Device>;
    async fn update(&self, input: &UpdateDevice) -> DomainResult<Device>;
    async fn delete(&self, id: DeviceId) -> DomainResult<u64>;
}

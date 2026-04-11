use async_trait::async_trait;

use crate::error::DomainResult;
use crate::models::device_type::{
    CreateDeviceType, DeviceType, DeviceTypeId, ModelId, UpdateDeviceType, Vendor,
};

#[async_trait]
pub trait DeviceTypeRepository: Send + Sync {
    async fn get_all(&self) -> DomainResult<Vec<DeviceType>>;
    async fn get_by_id(&self, id: DeviceTypeId) -> DomainResult<DeviceType>;
    async fn create(&self, input: &CreateDeviceType) -> DomainResult<DeviceType>;
    async fn update(&self, input: &UpdateDeviceType) -> DomainResult<DeviceType>;
    async fn delete(&self, id: DeviceTypeId) -> DomainResult<u64>;
    async fn find_by_vendor_and_model(
        &self,
        vendor: &Vendor,
        model_id: &ModelId,
    ) -> DomainResult<Option<DeviceType>>;
}

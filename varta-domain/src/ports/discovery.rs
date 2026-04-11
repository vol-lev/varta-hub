use async_trait::async_trait;

use crate::error::DomainResult;
use crate::models::device::{DeviceAddress, DeviceName};
use crate::models::device_type::{ModelId, Vendor};

pub struct DiscoveredDevice {
    pub device_address: DeviceAddress,
    pub friendly_name: DeviceName,
    pub vendor: Option<Vendor>,
    pub model_id: Option<ModelId>,
}

#[async_trait]
pub trait DiscoveryService: Send + Sync {
    async fn process_snapshot(&self, devices: Vec<DiscoveredDevice>) -> DomainResult<()>;
}

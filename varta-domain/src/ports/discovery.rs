use async_trait::async_trait;

use crate::error::DomainResult;

pub struct DiscoveredDevice {
    pub device_address: String,
    pub friendly_name: String,
}

#[async_trait]
pub trait DiscoveryService: Send + Sync {
    async fn process_snapshot(&self, devices: Vec<DiscoveredDevice>) -> DomainResult<()>;
}

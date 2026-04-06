use async_trait::async_trait;

use crate::error::DomainResult;
use crate::models::device::DeviceId;
use crate::models::sensor::{Sensor, SensorId};

#[async_trait]
pub trait SensorRepository: Send + Sync {
    async fn get_all(&self) -> DomainResult<Vec<Sensor>>;
    async fn get_by_id(&self, id: SensorId) -> DomainResult<Sensor>;
    async fn get_by_device(&self, device_id: DeviceId) -> DomainResult<Vec<Sensor>>;
    async fn create(&self, sensor: &Sensor) -> DomainResult<Sensor>;
    async fn delete(&self, id: SensorId) -> DomainResult<u64>;
}

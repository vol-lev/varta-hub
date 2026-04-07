use async_trait::async_trait;

use crate::error::DomainResult;
use crate::models::device::DeviceId;
use crate::models::sensor::{CreateSensor, Sensor, SensorId, UpdateSensor};

#[async_trait]
pub trait SensorRepository: Send + Sync {
    async fn get_all(&self) -> DomainResult<Vec<Sensor>>;
    async fn get_by_id(&self, id: SensorId) -> DomainResult<Sensor>;
    async fn get_by_device(&self, device_id: DeviceId) -> DomainResult<Vec<Sensor>>;
    async fn create(&self, input: &CreateSensor) -> DomainResult<Sensor>;
    async fn update(&self, input: &UpdateSensor) -> DomainResult<Sensor>;
    async fn delete(&self, id: SensorId) -> DomainResult<u64>;
}

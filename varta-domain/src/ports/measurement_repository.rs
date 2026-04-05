use async_trait::async_trait;

use crate::error::DomainResult;
use crate::models::measurement::Measurement;
use crate::models::sensor::SensorId;
use crate::models::tick::TickId;

#[async_trait]
pub trait MeasurementRepository: Send + Sync {
    async fn insert(&self, measurement: &Measurement) -> DomainResult<u64>;
    async fn insert_batch(&self, measurements: &[Measurement]) -> DomainResult<u64>;
    async fn query(
        &self,
        sensor_id: &SensorId,
        channel: &str,
        from: TickId,
        to: TickId,
    ) -> DomainResult<Vec<Measurement>>;
}

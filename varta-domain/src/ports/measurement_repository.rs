use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::error::DomainResult;
use crate::models::measurement::Measurement;
use crate::models::sensor::SensorId;

#[async_trait]
pub trait MeasurementRepository: Send + Sync {
    async fn insert(&self, measurement: &Measurement) -> DomainResult<u64>;
    async fn insert_batch(&self, measurements: &[Measurement]) -> DomainResult<u64>;
    async fn query(
        &self,
        sensor_id: SensorId,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> DomainResult<Vec<Measurement>>;
}

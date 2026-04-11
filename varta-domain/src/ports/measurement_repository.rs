use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::error::DomainResult;
use crate::models::measurement::{
    CreateMeasurement, Measurement, MeasurementDetail, TelemetryFilter,
};
use crate::models::sensor::SensorId;

#[async_trait]
pub trait MeasurementRepository: Send + Sync {
    async fn insert(&self, input: &CreateMeasurement) -> DomainResult<u64>;
    async fn insert_batch(&self, inputs: &[CreateMeasurement]) -> DomainResult<u64>;
    async fn query(
        &self,
        sensor_id: SensorId,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> DomainResult<Vec<Measurement>>;
    async fn query_detail(&self, filter: &TelemetryFilter) -> DomainResult<Vec<MeasurementDetail>>;
}

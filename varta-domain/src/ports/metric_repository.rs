use async_trait::async_trait;

use crate::error::DomainResult;
use crate::models::metric::{CreateMetric, Metric, MetricId, UpdateMetric};

#[async_trait]
pub trait MetricRepository: Send + Sync {
    async fn get_all(&self) -> DomainResult<Vec<Metric>>;
    async fn get_by_id(&self, id: MetricId) -> DomainResult<Metric>;
    async fn create(&self, input: &CreateMetric) -> DomainResult<Metric>;
    async fn update(&self, input: &UpdateMetric) -> DomainResult<Metric>;
    async fn delete(&self, id: MetricId) -> DomainResult<u64>;
}

use std::collections::HashMap;

use super::context::ServiceContext;
use crate::error::{DomainError, DomainResult};
use crate::models::device_type::SensorKey;
use crate::models::metric::MetricId;
use crate::models::sensor::{CreateSensor, Sensor, SensorId, SensorName, UpdateSensor};

pub async fn get_for_device(
    ctx: &ServiceContext,
    device_id: crate::models::device::DeviceId,
) -> DomainResult<Vec<Sensor>> {
    ctx.container.sensor_repo.get_by_device(device_id).await
}

pub async fn create(
    ctx: &mut ServiceContext,
    device_id: crate::models::device::DeviceId,
    key: String,
    sensor_name: Option<SensorName>,
    metric_id: MetricId,
    metadata_tags: Option<HashMap<String, String>>,
) -> DomainResult<Sensor> {
    let device = ctx.container.device_repo.get_by_id(device_id).await?;

    let sensor_metadata = match metadata_tags {
        Some(tags) => Some(ctx.container.metadata_repo.upsert(&tags).await?),
        None => None,
    };

    // effective = device tags merged with sensor-specific tags
    let mut effective_tags = device.metadata().tags().clone();
    if let Some(meta) = &sensor_metadata {
        effective_tags.extend(meta.tags().clone());
    }
    let effective_metadata = ctx.container.metadata_repo.upsert(&effective_tags).await?;

    let sensor = ctx
        .container
        .sensor_repo
        .create(&CreateSensor {
            device_id,
            key: SensorKey::new(key.clone()),
            sensor_name,
            metric_id,
            metadata: sensor_metadata,
            effective_metadata,
        })
        .await?;

    if let Some(map) = ctx.state.sensor_lookup.get_mut(device.name()) {
        map.insert(SensorKey::new(key), sensor.id());
    }

    Ok(sensor)
}

pub async fn get(ctx: &ServiceContext, id: SensorId) -> DomainResult<Sensor> {
    ctx.container.sensor_repo.get_by_id(id).await
}

pub async fn update(
    ctx: &mut ServiceContext,
    id: SensorId,
    key: String,
    sensor_name: Option<SensorName>,
    metric_id: MetricId,
    metadata_tags: Option<HashMap<String, String>>,
) -> DomainResult<Sensor> {
    let existing = ctx.container.sensor_repo.get_by_id(id).await?;
    let device = ctx
        .container
        .device_repo
        .get_by_id(existing.device_id())
        .await?;

    let sensor_metadata = match metadata_tags {
        Some(tags) => Some(ctx.container.metadata_repo.upsert(&tags).await?),
        None => None,
    };

    let mut effective_tags = device.metadata().tags().clone();
    if let Some(meta) = &sensor_metadata {
        effective_tags.extend(meta.tags().clone());
    }
    let effective_metadata = ctx.container.metadata_repo.upsert(&effective_tags).await?;

    let updated = ctx
        .container
        .sensor_repo
        .update(&UpdateSensor {
            id,
            device_id: existing.device_id(),
            key: SensorKey::new(key.clone()),
            sensor_name,
            metric_id,
            metadata: sensor_metadata,
            effective_metadata,
        })
        .await?;

    if let Some(map) = ctx.state.sensor_lookup.get_mut(device.name()) {
        map.remove(existing.key());
        map.insert(SensorKey::new(key), updated.id());
    }

    Ok(updated)
}

pub async fn delete(ctx: &mut ServiceContext, id: SensorId) -> DomainResult<()> {
    let sensor = ctx.container.sensor_repo.get_by_id(id).await?;
    let device = ctx
        .container
        .device_repo
        .get_by_id(sensor.device_id())
        .await?;

    let rows = ctx.container.sensor_repo.delete(id).await?;
    if rows == 0 {
        return Err(DomainError::NotFound {
            entity: "Sensor",
            id: id.into_inner().to_string(),
        });
    }

    if let Some(map) = ctx.state.sensor_lookup.get_mut(device.name()) {
        map.remove(sensor.key());
    }

    Ok(())
}

pub async fn list(ctx: &ServiceContext) -> DomainResult<Vec<Sensor>> {
    ctx.container.sensor_repo.get_all().await
}

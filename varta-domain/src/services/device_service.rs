use std::collections::HashMap;

use super::context::ServiceContext;
use crate::error::{DomainError, DomainResult};
use crate::models::device::{
    CreateDevice, Device, DeviceAddress, DeviceAggregate, DeviceId, DeviceName, UpdateDevice,
};
use crate::models::device_type::{DeviceType, DeviceTypeId, SensorKey};
use crate::models::metadata::Metadata;
use crate::models::sensor::{CreateSensor, Sensor, SensorId, SensorName};

pub async fn list(ctx: &ServiceContext) -> DomainResult<Vec<Device>> {
    ctx.container.device_repo.get_all().await
}

pub async fn get(ctx: &ServiceContext, id: DeviceId) -> DomainResult<Device> {
    ctx.container.device_repo.get_by_id(id).await
}

/// Builds and persists sensors for a device from its type definition.
/// Returns the created sensors and their (key -> id) map.
/// Caller decides whether to insert into sensor_lookup (active devices only).
pub async fn provision_sensors(
    ctx: &mut ServiceContext,
    device_id: DeviceId,
    device_type: &DeviceType,
    device_metadata: &Metadata,
) -> DomainResult<(Vec<Sensor>, HashMap<SensorKey, SensorId>)> {
    let mut sensors = Vec::new();
    let mut key_map = HashMap::new();

    for sensor_def in device_type.definition() {
        // merge: base type tags -> device tags -> sensor-specific tags
        let mut sensor_tags = device_type
            .base_metadata()
            .map(|m| m.tags().clone())
            .unwrap_or_default();
        sensor_tags.extend(device_metadata.tags().clone());
        sensor_tags.extend(sensor_def.tags().clone());

        let effective_metadata = ctx.container.metadata_repo.upsert(&sensor_tags).await?;
        let metric_id = sensor_def.metric().id();

        let sensor = ctx
            .container
            .sensor_repo
            .create(&CreateSensor {
                device_id,
                key: sensor_def.key().clone(),
                sensor_name: Some(SensorName::new(sensor_def.key().clone().into_inner())),
                metric_id,
                metadata: None,
                effective_metadata,
            })
            .await?;

        key_map.insert(sensor.key().clone(), sensor.id());
        sensors.push(sensor);
    }

    Ok((sensors, key_map))
}

pub async fn register(
    ctx: &mut ServiceContext,
    device_type_id: DeviceTypeId,
    device_name: DeviceName,
    metadata_tags: HashMap<String, String>,
) -> DomainResult<DeviceAggregate> {
    if ctx.state.devices.contains_key(&device_name) {
        return Err(DomainError::Duplicate {
            entity: "Device",
            id: device_name.clone().into_inner(),
        });
    }

    let device_type = ctx
        .state
        .device_types
        .get(&device_type_id)
        .ok_or_else(|| DomainError::NotFound {
            entity: "DeviceType",
            id: device_type_id.into_inner().to_string(),
        })?
        .clone();

    let device_metadata = ctx.container.metadata_repo.upsert(&metadata_tags).await?;

    let device = ctx
        .container
        .device_repo
        .create(&CreateDevice {
            name: device_name.clone(),
            device_type_id: Some(device_type_id),
            device_address: None,
            is_active: true,
            metadata: device_metadata.clone(),
        })
        .await?;

    let (sensors, key_map) =
        provision_sensors(ctx, device.id(), &device_type, &device_metadata).await?;

    let aggregate = DeviceAggregate::new(device, sensors);
    ctx.state
        .devices
        .insert(device_name.clone(), aggregate.clone());
    ctx.state.sensor_lookup.insert(device_name, key_map);
    Ok(aggregate)
}

pub async fn update(
    ctx: &mut ServiceContext,
    id: DeviceId,
    name: DeviceName,
    device_type_id: Option<DeviceTypeId>,
    device_address: Option<String>,
    is_active: bool,
    metadata_tags: HashMap<String, String>,
) -> DomainResult<Device> {
    let old_name = ctx.state.devices.iter().find_map(|(key, agg)| {
        if agg.device().id() == id {
            Some(key.clone())
        } else {
            None
        }
    });

    let metadata = ctx.container.metadata_repo.upsert(&metadata_tags).await?;
    let updated = ctx
        .container
        .device_repo
        .update(&UpdateDevice {
            id,
            name: name.clone(),
            device_type_id,
            device_address: device_address.map(DeviceAddress::from),
            is_active,
            metadata,
        })
        .await?;

    // Keep in-memory active-device indexes in sync with DB, including
    // inactive -> active and active -> inactive transitions.
    if updated.is_active() {
        let sensors = if let Some(old) = old_name {
            let sensors = ctx
                .state
                .devices
                .remove(&old)
                .map(|agg| agg.sensors().clone())
                .unwrap_or_default();
            ctx.state.sensor_lookup.remove(&old);
            sensors
        } else {
            ctx.container.sensor_repo.get_by_device(id).await?
        };

        let mut key_map = HashMap::new();
        for sensor in &sensors {
            key_map.insert(sensor.key().clone(), sensor.id());
        }

        ctx.state
            .devices
            .insert(name.clone(), DeviceAggregate::new(updated.clone(), sensors));
        ctx.state.sensor_lookup.insert(name.clone(), key_map);
        ctx.state.quarantine.retain(|_, device_id| *device_id != id);
    } else {
        if let Some(old) = old_name {
            ctx.state.devices.remove(&old);
            ctx.state.sensor_lookup.remove(&old);
        }
        ctx.state.devices.remove(&name);
        ctx.state.sensor_lookup.remove(&name);

        if let Some(addr) = updated.device_address() {
            ctx.state.quarantine.insert(addr.clone(), updated.id());
        }
    }

    Ok(updated)
}

pub async fn delete(ctx: &mut ServiceContext, id: DeviceId) -> DomainResult<()> {
    let rows = ctx.container.device_repo.delete(id).await?;
    if rows == 0 {
        return Err(DomainError::NotFound {
            entity: "Device",
            id: id.into_inner().to_string(),
        });
    }

    let key_to_remove = ctx.state.devices.iter().find_map(|(key, agg)| {
        if agg.device().id() == id {
            Some(key.clone())
        } else {
            None
        }
    });

    if let Some(key) = key_to_remove {
        ctx.state.devices.remove(&key);
        ctx.state.sensor_lookup.remove(&key);
    }
    ctx.state.quarantine.retain(|_, device_id| *device_id != id);

    Ok(())
}

pub async fn create(
    ctx: &mut ServiceContext,
    name: DeviceName,
    device_type_id: Option<DeviceTypeId>,
    device_address: Option<DeviceAddress>,
    is_active: bool,
    metadata_tags: HashMap<String, String>,
) -> DomainResult<Device> {
    let metadata = ctx.container.metadata_repo.upsert(&metadata_tags).await?;
    let device = ctx
        .container
        .device_repo
        .create(&CreateDevice {
            name: name.clone(),
            device_type_id,
            device_address,
            is_active,
            metadata,
        })
        .await?;
    if device.is_active() {
        ctx.state
            .devices
            .insert(name.clone(), DeviceAggregate::new(device.clone(), vec![]));
        ctx.state
            .sensor_lookup
            .insert(name, HashMap::<SensorKey, _>::new());
    }
    Ok(device)
}

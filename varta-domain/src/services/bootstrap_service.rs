use std::collections::HashMap;

use tracing::error;

use super::context::ServiceContext;
use crate::models::device::DeviceAggregate;
use crate::models::device_type::SensorKey;

/// Loads device types, active devices, and their sensors into in-memory state on startup.
pub async fn load(ctx: &mut ServiceContext) {
    // Pre-load empty metadata once so measurements don't need a per-reading upsert.
    match ctx.container.metadata_repo.upsert(&HashMap::new()).await {
        Ok(m) => ctx.state.set_default_meta(m.id().into_inner()),
        Err(e) => error!("Failed to upsert default metadata: {e}"),
    }

    match ctx.container.device_type_repo.get_all().await {
        Ok(types) => {
            for dt in types {
                ctx.state.device_types.insert(dt.id(), dt);
            }
        }
        Err(e) => error!("Failed to load device types from DB: {e}"),
    }

    match ctx.container.device_repo.get_all().await {
        Ok(devices) => {
            for device in devices {
                if !device.is_active() {
                    if let Some(addr) = device.device_address() {
                        ctx.state.quarantine.insert(addr.to_string(), device.id());
                    }
                    continue;
                }

                let device_id = device.id();
                let name = device.name().to_string();

                match ctx.container.sensor_repo.get_by_device(device_id).await {
                    Ok(sensors) => {
                        let mut key_map: HashMap<SensorKey, _> = HashMap::new();
                        for s in &sensors {
                            key_map.insert(s.key().clone(), s.id());
                        }
                        ctx.state.sensor_lookup.insert(name.clone(), key_map);
                        ctx.state
                            .devices
                            .insert(name, DeviceAggregate::new(device, sensors));
                    }
                    Err(e) => {
                        error!("Failed to load sensors for device {device_id:?}: {e}")
                    }
                }
            }
        }
        Err(e) => error!("Failed to load devices from DB: {e}"),
    }
}

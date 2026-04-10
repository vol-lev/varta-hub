use std::collections::HashMap;

use chrono::Utc;
use tracing::{error, info, warn};

use super::context::ServiceContext;
use crate::models::device::CreateDevice;
use crate::models::device_type::SensorKey;
use crate::models::snapshot::{SensorSnapshot, SystemInstant};
use crate::models::value::SensorValue;

pub(super) async fn announce_device(
    ctx: &mut ServiceContext,
    device_address: String,
    friendly_name: String,
) {
    if ctx.state.quarantine.contains_key(&device_address) {
        return;
    }

    match ctx.device_repo.get_by_device_address(&device_address).await {
        Ok(Some(device)) => {
            if device.is_active() {
                return;
            }
            ctx.state.quarantine.insert(device_address, device.id());
        }
        Ok(None) => {
            let tags = HashMap::new();
            let metadata = match ctx.metadata_repo.upsert(&tags).await {
                Ok(m) => m,
                Err(e) => {
                    error!("AnnounceDevice: failed to upsert metadata for {device_address}: {e}");
                    return;
                }
            };
            match ctx
                .device_repo
                .create(&CreateDevice {
                    name: friendly_name,
                    device_type_id: None,
                    device_address: Some(device_address.clone()),
                    is_active: false,
                    metadata,
                })
                .await
            {
                Ok(device) => {
                    info!("quarantined new device {device_address}");
                    ctx.state.quarantine.insert(device_address, device.id());
                }
                Err(e) => {
                    error!(
                        "AnnounceDevice: failed to create quarantine record for {device_address}: {e}"
                    );
                }
            }
        }
        Err(e) => {
            error!("AnnounceDevice: DB lookup failed for {device_address}: {e}");
        }
    }
}

pub(super) fn update_sensor_value(
    ctx: &mut ServiceContext,
    device_name: &str,
    sensor_key: &SensorKey,
    value: SensorValue,
) {
    let Some(key_map) = ctx.state.sensor_lookup.get(device_name) else {
        warn!("UpdateSensorValue: unknown device '{device_name}'");
        return;
    };
    let Some(&sensor_id) = key_map.get(sensor_key) else {
        warn!(
            "UpdateSensorValue: unknown sensor key '{}' on device '{device_name}'",
            sensor_key.clone().into_inner()
        );
        return;
    };
    let snapshot = SensorSnapshot::new(sensor_id, value, Utc::now());
    ctx.state.instant.update_reading(snapshot);
}

pub(super) fn snapshot(ctx: &ServiceContext) -> &SystemInstant {
    &ctx.state.instant
}

use std::collections::HashMap;

use chrono::Utc;
use tracing::{error, info, warn};

use super::context::ServiceContext;
use crate::models::AsWritable;
use crate::models::device::CreateDevice;
use crate::models::device_type::SensorKey;
use crate::models::snapshot::{SensorSnapshot, SystemInstant};
use crate::models::value::SensorValue;

pub(super) async fn announce_device(
    ctx: &mut ServiceContext,
    device_address: String,
    friendly_name: String,
    vendor: Option<String>,
    model_id: Option<String>,
) {
    if ctx.state.quarantine.contains_key(&device_address) {
        return;
    }

    // Try to resolve device type from vendor + model if both are present.
    let resolved_type_id = resolve_device_type(ctx, vendor.as_deref(), model_id.as_deref()).await;

    match ctx.device_repo.get_by_device_address(&device_address).await {
        Ok(Some(device)) => {
            if device.is_active() {
                return;
            }
            // If device has no type yet and we resolved one, update it now.
            if device.device_type_id().is_none() {
                if let Some(type_id) = resolved_type_id {
                    let mut writable = device.as_writable();
                    writable.device_type_id = Some(type_id);
                    match ctx.device_repo.update(&writable).await {
                        Ok(_) => {
                            info!(
                                "assigned device type {type_id:?} to existing device {device_address}"
                            );
                        }
                        Err(e) => {
                            error!(
                                "AnnounceDevice: failed to update device type for {device_address}: {e}"
                            );
                        }
                    }
                }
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
                    device_type_id: resolved_type_id,
                    device_address: Some(device_address.clone()),
                    is_active: false,
                    metadata,
                })
                .await
            {
                Ok(device) => {
                    if resolved_type_id.is_some() {
                        info!(
                            "quarantined new device {device_address} with resolved type {:?}",
                            resolved_type_id
                        );
                    } else {
                        info!("quarantined new device {device_address}");
                    }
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

async fn resolve_device_type(
    ctx: &ServiceContext,
    vendor: Option<&str>,
    model_id: Option<&str>,
) -> Option<crate::models::device_type::DeviceTypeId> {
    let (vendor, model_id) = vendor.zip(model_id)?;
    match ctx
        .device_type_repo
        .find_by_vendor_and_model(vendor, model_id)
        .await
    {
        Ok(Some(dt)) => Some(dt.id()),
        Ok(None) => None,
        Err(e) => {
            warn!("AnnounceDevice: type lookup failed for {vendor}/{model_id}: {e}");
            None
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

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;

    use crate::error::{DomainError, DomainResult};
    use crate::models::device::{CreateDevice, Device, DeviceId, UpdateDevice};
    use crate::models::device_type::{
        CreateDeviceType, DeviceType, DeviceTypeId, DeviceTypeName, UpdateDeviceType,
    };
    use crate::models::metadata::{MetaValueId, Metadata};
    use crate::models::sensor::{CreateSensor, Sensor, SensorId, UpdateSensor};
    use crate::ports::device_repository::DeviceRepository;
    use crate::ports::device_type_repository::DeviceTypeRepository;
    use crate::ports::metadata_repository::MetadataRepository;
    use crate::ports::sensor_repository::SensorRepository;
    use crate::services::HubDomain;

    fn empty_meta() -> Metadata {
        Metadata::new(MetaValueId::new(1), HashMap::new())
    }

    fn make_device_type(id: i64, vendor: &str, model: &str) -> DeviceType {
        DeviceType::new(
            DeviceTypeId::new(id),
            vendor.to_string(),
            DeviceTypeName::new("Test Type".to_string()),
            vec![],
            None,
            Some(model.to_string()),
        )
    }

    fn make_inactive_device(id: i64, addr: &str, type_id: Option<i64>) -> Device {
        Device::new(
            DeviceId::new(id),
            "test".to_string(),
            type_id.map(DeviceTypeId::new),
            Some(addr.to_string()),
            false,
            empty_meta(),
        )
    }

    struct StubMetadataRepo;

    #[async_trait]
    impl MetadataRepository for StubMetadataRepo {
        async fn get_by_id(&self, id: MetaValueId) -> DomainResult<Metadata> {
            Ok(Metadata::new(id, HashMap::new()))
        }
        async fn upsert(&self, _: &HashMap<String, String>) -> DomainResult<Metadata> {
            Ok(empty_meta())
        }
    }

    struct StubSensorRepo;

    #[async_trait]
    impl SensorRepository for StubSensorRepo {
        async fn get_all(&self) -> DomainResult<Vec<Sensor>> {
            Ok(vec![])
        }
        async fn get_by_id(&self, _: SensorId) -> DomainResult<Sensor> {
            unreachable!()
        }
        async fn get_by_device(&self, _: DeviceId) -> DomainResult<Vec<Sensor>> {
            Ok(vec![])
        }
        async fn create(&self, _: &CreateSensor) -> DomainResult<Sensor> {
            unreachable!()
        }
        async fn update(&self, _: &UpdateSensor) -> DomainResult<Sensor> {
            unreachable!()
        }
        async fn delete(&self, _: SensorId) -> DomainResult<u64> {
            unreachable!()
        }
    }

    struct StubDeviceTypeRepo {
        hit: Option<DeviceType>,
    }

    #[async_trait]
    impl DeviceTypeRepository for StubDeviceTypeRepo {
        async fn get_all(&self) -> DomainResult<Vec<DeviceType>> {
            Ok(vec![])
        }
        async fn get_by_id(&self, id: DeviceTypeId) -> DomainResult<DeviceType> {
            Err(DomainError::NotFound {
                entity: "DeviceType",
                id: id.into_inner().to_string(),
            })
        }
        async fn create(&self, _: &CreateDeviceType) -> DomainResult<DeviceType> {
            unreachable!()
        }
        async fn update(&self, _: &UpdateDeviceType) -> DomainResult<DeviceType> {
            unreachable!()
        }
        async fn delete(&self, _: DeviceTypeId) -> DomainResult<u64> {
            unreachable!()
        }
        async fn find_by_vendor_and_model(
            &self,
            _: &str,
            _: &str,
        ) -> DomainResult<Option<DeviceType>> {
            Ok(self.hit.clone())
        }
    }

    struct MockDeviceRepo {
        preset: Option<Device>,
        created: Arc<Mutex<Vec<CreateDevice>>>,
        updated: Arc<Mutex<Vec<UpdateDevice>>>,
    }

    #[async_trait]
    impl DeviceRepository for MockDeviceRepo {
        async fn get_all(&self) -> DomainResult<Vec<Device>> {
            Ok(vec![])
        }
        async fn get_by_id(&self, _: DeviceId) -> DomainResult<Device> {
            unreachable!()
        }
        async fn get_by_device_address(&self, _: &str) -> DomainResult<Option<Device>> {
            Ok(self.preset.clone())
        }
        async fn create(&self, input: &CreateDevice) -> DomainResult<Device> {
            let device = Device::new(
                DeviceId::new(99),
                input.name.clone(),
                input.device_type_id,
                input.device_address.clone(),
                false,
                input.metadata.clone(),
            );
            self.created.lock().unwrap().push(input.clone());
            Ok(device)
        }
        async fn update(&self, input: &UpdateDevice) -> DomainResult<Device> {
            let device = Device::new(
                input.id,
                input.name.clone(),
                input.device_type_id,
                input.device_address.clone(),
                input.is_active,
                input.metadata.clone(),
            );
            self.updated.lock().unwrap().push(input.clone());
            Ok(device)
        }
        async fn delete(&self, _: DeviceId) -> DomainResult<u64> {
            unreachable!()
        }
    }

    fn build_hub(
        dt_repo: Box<dyn DeviceTypeRepository>,
        dev_repo: Box<dyn DeviceRepository>,
    ) -> HubDomain {
        HubDomain::new(
            dt_repo,
            dev_repo,
            Box::new(StubSensorRepo),
            Box::new(StubMetadataRepo),
        )
    }

    #[tokio::test]
    async fn new_device_gets_type_when_match_found() {
        let dt = make_device_type(5, "ACME", "model-1");
        let created = Arc::new(Mutex::new(vec![]));
        let repo = MockDeviceRepo {
            preset: None,
            created: Arc::clone(&created),
            updated: Arc::new(Mutex::new(vec![])),
        };
        let mut hub = build_hub(
            Box::new(StubDeviceTypeRepo { hit: Some(dt) }),
            Box::new(repo),
        );
        hub.announce_device(
            "0xAA".into(),
            "sensor".into(),
            Some("ACME".into()),
            Some("model-1".into()),
        )
        .await;

        let calls = created.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].device_type_id, Some(DeviceTypeId::new(5)));
    }

    #[tokio::test]
    async fn new_device_stays_untyped_when_no_match() {
        let created = Arc::new(Mutex::new(vec![]));
        let repo = MockDeviceRepo {
            preset: None,
            created: Arc::clone(&created),
            updated: Arc::new(Mutex::new(vec![])),
        };
        let mut hub = build_hub(Box::new(StubDeviceTypeRepo { hit: None }), Box::new(repo));
        hub.announce_device(
            "0xBB".into(),
            "unknown".into(),
            Some("UNKNOWN".into()),
            Some("nope".into()),
        )
        .await;

        let calls = created.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].device_type_id, None);
    }

    #[tokio::test]
    async fn existing_untyped_device_gets_type_assigned() {
        let dt = make_device_type(7, "ACME", "model-2");
        let existing = make_inactive_device(10, "0xCC", None);
        let updated = Arc::new(Mutex::new(vec![]));
        let repo = MockDeviceRepo {
            preset: Some(existing),
            created: Arc::new(Mutex::new(vec![])),
            updated: Arc::clone(&updated),
        };
        let mut hub = build_hub(
            Box::new(StubDeviceTypeRepo { hit: Some(dt) }),
            Box::new(repo),
        );
        hub.announce_device(
            "0xCC".into(),
            "sensor".into(),
            Some("ACME".into()),
            Some("model-2".into()),
        )
        .await;

        let calls = updated.lock().unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].device_type_id, Some(DeviceTypeId::new(7)));
    }

    #[tokio::test]
    async fn existing_typed_device_type_is_not_overwritten() {
        let dt = make_device_type(7, "ACME", "model-3");
        let existing = make_inactive_device(11, "0xDD", Some(3)); // already typed
        let updated = Arc::new(Mutex::new(vec![]));
        let repo = MockDeviceRepo {
            preset: Some(existing),
            created: Arc::new(Mutex::new(vec![])),
            updated: Arc::clone(&updated),
        };
        let mut hub = build_hub(
            Box::new(StubDeviceTypeRepo { hit: Some(dt) }),
            Box::new(repo),
        );
        hub.announce_device(
            "0xDD".into(),
            "sensor".into(),
            Some("ACME".into()),
            Some("model-3".into()),
        )
        .await;

        // existing type should not be touched
        let calls = updated.lock().unwrap();
        assert_eq!(calls.len(), 0);
    }
}

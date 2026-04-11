use std::collections::HashMap;

use chrono::Utc;
use tracing::{error, info, warn};

use super::context::ServiceContext;
use crate::models::AsWritable;
use crate::models::device::{CreateDevice, DeviceAddress, DeviceId, DeviceName};
use crate::models::device_type::{DeviceType, ModelId, Vendor};
use crate::models::measurement::CreateMeasurement;
use crate::models::measurement_type::MeasurementTypeId;
use crate::models::metadata::Metadata;
use crate::models::pulse::PulseReading;
use crate::models::snapshot::{SensorSnapshot, SystemInstant};
use crate::models::value::SensorValue;

pub async fn announce_device(
    ctx: &mut ServiceContext,
    device_address: DeviceAddress,
    friendly_name: DeviceName,
    vendor: Option<Vendor>,
    model_id: Option<ModelId>,
) {
    if ctx.state.quarantine.contains_key(&device_address) {
        return;
    }

    // Try to resolve device type from vendor + model if both are present.
    let resolved_type = resolve_device_type(ctx, vendor.as_ref(), model_id.as_ref()).await;

    match ctx
        .container
        .device_repo
        .get_by_device_address(&device_address)
        .await
    {
        Ok(Some(device)) => {
            if device.is_active() {
                return;
            }
            match (device.device_type_id(), &resolved_type) {
                (None, Some(dt)) => {
                    let mut writable = device.as_writable();
                    writable.device_type_id = Some(dt.id());
                    match ctx.container.device_repo.update(&writable).await {
                        Ok(_) => {
                            info!(
                                "assigned device type {:?} to existing device {device_address}",
                                dt.id()
                            );
                            provision_for_quarantine(
                                ctx,
                                device.id(),
                                dt,
                                device.metadata(),
                                &device_address,
                            )
                            .await;
                        }
                        Err(e) => {
                            error!(
                                "AnnounceDevice: failed to update device type for {device_address}: {e}"
                            );
                        }
                    }
                }
                (Some(type_id), _) => {
                    if let Some(dt) = ctx.state.device_types.get(&type_id).cloned() {
                        provision_for_quarantine(
                            ctx,
                            device.id(),
                            &dt,
                            device.metadata(),
                            &device_address,
                        )
                        .await;
                    }
                }
                _ => {}
            }
            ctx.state.quarantine.insert(device_address, device.id());
        }
        Ok(None) => {
            let tags = HashMap::new();
            let metadata = match ctx.container.metadata_repo.upsert(&tags).await {
                Ok(m) => m,
                Err(e) => {
                    error!("AnnounceDevice: failed to upsert metadata for {device_address}: {e}");
                    return;
                }
            };
            let type_id = resolved_type.as_ref().map(|dt| dt.id());
            match ctx
                .container
                .device_repo
                .create(&CreateDevice {
                    name: friendly_name,
                    device_type_id: type_id,
                    device_address: Some(device_address.clone()),
                    is_active: false,
                    metadata,
                })
                .await
            {
                Ok(device) => {
                    if let Some(ref dt) = resolved_type {
                        info!(
                            "quarantined new device {device_address} with resolved type {:?}",
                            dt.id()
                        );
                        provision_for_quarantine(
                            ctx,
                            device.id(),
                            dt,
                            device.metadata(),
                            &device_address,
                        )
                        .await;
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
    vendor: Option<&Vendor>,
    model_id: Option<&ModelId>,
) -> Option<DeviceType> {
    let (vendor, model_id) = vendor.zip(model_id)?;
    match ctx
        .container
        .device_type_repo
        .find_by_vendor_and_model(vendor, model_id)
        .await
    {
        Ok(Some(dt)) => Some(dt),
        Ok(None) => None,
        Err(e) => {
            warn!("AnnounceDevice: type lookup failed for {vendor}/{model_id}: {e}");
            None
        }
    }
}

/// Provisions sensors for a quarantined/inactive device. Idempotent - skips if sensors exist.
/// Does not touch sensor_lookup since the device is inactive.
async fn provision_for_quarantine(
    ctx: &mut ServiceContext,
    device_id: DeviceId,
    device_type: &DeviceType,
    device_metadata: &Metadata,
    device_address: &DeviceAddress,
) {
    if device_type.definition().is_empty() {
        return;
    }
    match ctx.container.sensor_repo.get_by_device(device_id).await {
        Ok(existing) if !existing.is_empty() => {
            info!("skipping sensor provisioning for {device_address}: sensors already exist");
            return;
        }
        Err(e) => {
            error!("AnnounceDevice: sensor check failed for {device_address}: {e}");
            return;
        }
        Ok(_) => {}
    }
    match super::device_service::provision_sensors(ctx, device_id, device_type, device_metadata)
        .await
    {
        Ok((sensors, _)) => {
            info!(
                "provisioned {} sensors for quarantined device {device_address}",
                sensors.len()
            );
        }
        Err(e) => {
            error!("AnnounceDevice: sensor provisioning failed for {device_address}: {e}");
        }
    }
}

pub async fn apply_pulse_tick(ctx: &mut ServiceContext, readings: Vec<PulseReading>) {
    if readings.is_empty() {
        return;
    }

    let now = Utc::now();
    let mut to_persist: Vec<CreateMeasurement> = Vec::with_capacity(readings.len());

    for reading in readings {
        let Some(key_map) = ctx.state.sensor_lookup.get(&reading.device_name) else {
            warn!("PulseTick: unknown device '{}'", reading.device_name);
            continue;
        };
        let Some(&sensor_id) = key_map.get(&reading.sensor_key) else {
            warn!(
                "PulseTick: unknown sensor key '{}' on device '{}'",
                reading.sensor_key.to_string(),
                reading.device_name
            );
            continue;
        };

        let snapshot = SensorSnapshot::new(sensor_id, reading.value.clone(), reading.ts);
        ctx.state.instant.update_reading(snapshot);

        if let Some(ref meta) = ctx.state.default_meta {
            let measurement_type_id = measurement_type_for(&reading.value);
            to_persist.push(CreateMeasurement {
                tick_ts: now,
                reading_ts: reading.ts,
                sensor_id,
                metadata: meta.clone(),
                measurement_type_id,
                value: reading.value,
            });
        }
    }

    if to_persist.is_empty() {
        return;
    }

    // consider(pulse): quantize tick_ts to a fixed offset from some project epoch
    if let Err(e) = ctx
        .container
        .measurement_repo
        .insert_batch(&to_persist)
        .await
    {
        error!(
            "PulseTick: batch insert failed ({} rows): {e}",
            to_persist.len()
        );
    }
}

fn measurement_type_for(value: &SensorValue) -> MeasurementTypeId {
    match value {
        SensorValue::Metric(_) => MeasurementTypeId::Metric,
        SensorValue::Indicator(_) => MeasurementTypeId::Indicator,
        SensorValue::Status(_) => MeasurementTypeId::Status,
        SensorValue::Vector(_) => MeasurementTypeId::Vector,
    }
}

pub fn snapshot(ctx: &ServiceContext) -> &SystemInstant {
    &ctx.state.instant
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;

    use crate::error::{DomainError, DomainResult};
    use crate::models::device::{
        CreateDevice, Device, DeviceAddress, DeviceId, DeviceName, UpdateDevice,
    };
    use crate::models::device_type::{
        CreateDeviceType, DeviceType, DeviceTypeId, DeviceTypeName, ModelId, SensorDefinition,
        UpdateDeviceType, Vendor,
    };
    use crate::models::measurement::{CreateMeasurement, Measurement, TelemetryFilter};
    use crate::models::measurement_type::MeasurementTypeId;
    use crate::models::metadata::{MetaValueId, Metadata};
    use crate::models::metric::{Metric, MetricId, MetricName};
    use crate::models::sensor::{CreateSensor, Sensor, SensorId, UpdateSensor};
    use crate::ports::device_repository::DeviceRepository;
    use crate::ports::device_type_repository::DeviceTypeRepository;
    use crate::ports::measurement_repository::MeasurementRepository;
    use crate::ports::metadata_repository::MetadataRepository;
    use crate::ports::sensor_repository::SensorRepository;
    use crate::services::{ServiceContainer, ServiceContext};

    fn empty_meta() -> Metadata {
        Metadata::new(MetaValueId::new(1), HashMap::new())
    }

    fn make_device_type(id: i64, vendor: &str, model: &str) -> DeviceType {
        DeviceType::new(
            DeviceTypeId::new(id),
            Vendor::new(vendor.to_string()),
            DeviceTypeName::new("Test Type".to_string()),
            vec![],
            None,
            Some(ModelId::new(model.to_string())),
        )
    }

    fn make_inactive_device(id: i64, addr: &str, type_id: Option<i64>) -> Device {
        Device::new(
            DeviceId::new(id),
            DeviceName::new("test".to_string()),
            type_id.map(DeviceTypeId::new),
            Some(DeviceAddress::new(addr.to_string())),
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

    struct StubMeasurementRepo;

    #[async_trait]
    impl MeasurementRepository for StubMeasurementRepo {
        async fn insert(&self, _: &CreateMeasurement) -> DomainResult<u64> {
            Ok(1)
        }
        async fn insert_batch(&self, inputs: &[CreateMeasurement]) -> DomainResult<u64> {
            Ok(inputs.len() as u64)
        }
        async fn query(
            &self,
            _: SensorId,
            _: chrono::DateTime<chrono::Utc>,
            _: chrono::DateTime<chrono::Utc>,
        ) -> DomainResult<Vec<Measurement>> {
            Ok(vec![])
        }
        async fn query_detail(
            &self,
            _: &TelemetryFilter,
        ) -> DomainResult<Vec<crate::models::measurement::MeasurementDetail>> {
            Ok(vec![])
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
            _: &Vendor,
            _: &ModelId,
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
        async fn get_by_device_address(&self, _: &DeviceAddress) -> DomainResult<Option<Device>> {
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
    ) -> ServiceContext {
        ServiceContext::new(ServiceContainer::new(
            dt_repo,
            dev_repo,
            Box::new(StubSensorRepo),
            Box::new(StubMetadataRepo),
            Box::new(StubMeasurementRepo),
        ))
    }

    fn build_hub_full(
        dt_repo: Box<dyn DeviceTypeRepository>,
        dev_repo: Box<dyn DeviceRepository>,
        sensor_repo: Box<dyn SensorRepository>,
    ) -> ServiceContext {
        ServiceContext::new(ServiceContainer::new(
            dt_repo,
            dev_repo,
            sensor_repo,
            Box::new(StubMetadataRepo),
            Box::new(StubMeasurementRepo),
        ))
    }

    fn make_metric() -> Metric {
        Metric::new(
            MetricId::new(1),
            MetricName::new("metric".to_string()),
            None,
            MeasurementTypeId::Metric,
            None,
        )
    }

    fn make_sensor_def(key: &str) -> SensorDefinition {
        SensorDefinition::new(
            crate::models::device_type::SensorKey::new(key.to_string()),
            make_metric(),
            HashMap::new(),
        )
    }

    fn make_typed_device_type(id: i64) -> DeviceType {
        DeviceType::new(
            DeviceTypeId::new(id),
            Vendor::new("ACME".to_string()),
            DeviceTypeName::new("Typed".to_string()),
            vec![make_sensor_def("battery"), make_sensor_def("temp")],
            None,
            Some(ModelId::new("model-typed".to_string())),
        )
    }

    fn make_sensor(id: i64, device_id: i64, key: &str) -> Sensor {
        Sensor::new(
            SensorId::new(id),
            DeviceId::new(device_id),
            crate::models::device_type::SensorKey::new(key.to_string()),
            None,
            MetricId::new(1),
            None,
            empty_meta(),
        )
    }

    struct MockSensorRepo {
        existing: Vec<Sensor>,
        created: Arc<Mutex<Vec<CreateSensor>>>,
    }

    #[async_trait]
    impl SensorRepository for MockSensorRepo {
        async fn get_all(&self) -> DomainResult<Vec<Sensor>> {
            Ok(vec![])
        }
        async fn get_by_id(&self, _: SensorId) -> DomainResult<Sensor> {
            unreachable!()
        }
        async fn get_by_device(&self, _: DeviceId) -> DomainResult<Vec<Sensor>> {
            Ok(self.existing.clone())
        }
        async fn create(&self, input: &CreateSensor) -> DomainResult<Sensor> {
            let s = Sensor::new(
                SensorId::new(100),
                input.device_id,
                input.key.clone(),
                input.sensor_name.clone(),
                input.metric_id,
                None,
                input.effective_metadata.clone(),
            );
            self.created.lock().unwrap().push(input.clone());
            Ok(s)
        }
        async fn update(&self, _: &UpdateSensor) -> DomainResult<Sensor> {
            unreachable!()
        }
        async fn delete(&self, _: SensorId) -> DomainResult<u64> {
            unreachable!()
        }
    }

    // Device type repo that supports both get_all (for state loading) and find_by_vendor_and_model.
    struct ConfigurableDeviceTypeRepo {
        all: Vec<DeviceType>,
        hit: Option<DeviceType>,
    }

    #[async_trait]
    impl DeviceTypeRepository for ConfigurableDeviceTypeRepo {
        async fn get_all(&self) -> DomainResult<Vec<DeviceType>> {
            Ok(self.all.clone())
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
            _: &Vendor,
            _: &ModelId,
        ) -> DomainResult<Option<DeviceType>> {
            Ok(self.hit.clone())
        }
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
        super::announce_device(
            &mut hub,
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
        super::announce_device(
            &mut hub,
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
        super::announce_device(
            &mut hub,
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
        super::announce_device(
            &mut hub,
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

    #[tokio::test]
    async fn new_device_with_type_provisions_sensors() {
        let dt = make_typed_device_type(5);
        let created_devs = Arc::new(Mutex::new(vec![]));
        let created_sensors = Arc::new(Mutex::new(vec![]));
        let repo = MockDeviceRepo {
            preset: None,
            created: Arc::clone(&created_devs),
            updated: Arc::new(Mutex::new(vec![])),
        };
        let mut hub = build_hub_full(
            Box::new(StubDeviceTypeRepo { hit: Some(dt) }),
            Box::new(repo),
            Box::new(MockSensorRepo {
                existing: vec![],
                created: Arc::clone(&created_sensors),
            }),
        );
        super::announce_device(
            &mut hub,
            "0xAA".into(),
            "sensor".into(),
            Some("ACME".into()),
            Some("model-typed".into()),
        )
        .await;

        let sensors = created_sensors.lock().unwrap();
        assert_eq!(sensors.len(), 2, "expected battery + temp");
    }

    #[tokio::test]
    async fn existing_untyped_device_gets_type_and_sensors() {
        let dt = make_typed_device_type(7);
        let existing = make_inactive_device(10, "0xCC", None);
        let created_sensors = Arc::new(Mutex::new(vec![]));
        let repo = MockDeviceRepo {
            preset: Some(existing),
            created: Arc::new(Mutex::new(vec![])),
            updated: Arc::new(Mutex::new(vec![])),
        };
        let mut hub = build_hub_full(
            Box::new(StubDeviceTypeRepo { hit: Some(dt) }),
            Box::new(repo),
            Box::new(MockSensorRepo {
                existing: vec![],
                created: Arc::clone(&created_sensors),
            }),
        );
        super::announce_device(
            &mut hub,
            "0xCC".into(),
            "sensor".into(),
            Some("ACME".into()),
            Some("model-typed".into()),
        )
        .await;

        let sensors = created_sensors.lock().unwrap();
        assert_eq!(sensors.len(), 2, "expected battery + temp");
    }

    #[tokio::test]
    async fn existing_typed_device_with_no_sensors_gets_backfilled() {
        let dt = make_typed_device_type(3);
        let existing = make_inactive_device(10, "0xEE", Some(3));
        let created_sensors = Arc::new(Mutex::new(vec![]));
        let repo = MockDeviceRepo {
            preset: Some(existing),
            created: Arc::new(Mutex::new(vec![])),
            updated: Arc::new(Mutex::new(vec![])),
        };
        let mut hub = build_hub_full(
            Box::new(ConfigurableDeviceTypeRepo {
                all: vec![dt],
                hit: None,
            }),
            Box::new(repo),
            Box::new(MockSensorRepo {
                existing: vec![],
                created: Arc::clone(&created_sensors),
            }),
        );
        // load_from_db populates state.device_types so the backfill lookup works
        crate::services::bootstrap_service::load(&mut hub).await;
        super::announce_device(&mut hub, "0xEE".into(), "sensor".into(), None, None).await;

        let sensors = created_sensors.lock().unwrap();
        assert_eq!(sensors.len(), 2, "expected backfilled battery + temp");
    }

    #[tokio::test]
    async fn repeated_announce_does_not_duplicate_sensors() {
        let dt = make_typed_device_type(5);
        let created_sensors = Arc::new(Mutex::new(vec![]));
        let repo = MockDeviceRepo {
            preset: None,
            created: Arc::new(Mutex::new(vec![])),
            updated: Arc::new(Mutex::new(vec![])),
        };
        let mut hub = build_hub_full(
            Box::new(StubDeviceTypeRepo { hit: Some(dt) }),
            Box::new(repo),
            Box::new(MockSensorRepo {
                existing: vec![],
                created: Arc::clone(&created_sensors),
            }),
        );
        super::announce_device(
            &mut hub,
            "0xAA".into(),
            "sensor".into(),
            Some("ACME".into()),
            Some("model-typed".into()),
        )
        .await;
        // second call hits the quarantine guard and returns early
        super::announce_device(
            &mut hub,
            "0xAA".into(),
            "sensor".into(),
            Some("ACME".into()),
            Some("model-typed".into()),
        )
        .await;

        let sensors = created_sensors.lock().unwrap();
        assert_eq!(sensors.len(), 2, "sensors should be created only once");
    }

    #[tokio::test]
    async fn idempotent_when_sensors_already_exist() {
        let dt = make_typed_device_type(5);
        let preexisting = vec![make_sensor(1, 99, "battery"), make_sensor(2, 99, "temp")];
        let created_sensors = Arc::new(Mutex::new(vec![]));
        let repo = MockDeviceRepo {
            preset: None,
            created: Arc::new(Mutex::new(vec![])),
            updated: Arc::new(Mutex::new(vec![])),
        };
        let mut hub = build_hub_full(
            Box::new(StubDeviceTypeRepo { hit: Some(dt) }),
            Box::new(repo),
            Box::new(MockSensorRepo {
                existing: preexisting,
                created: Arc::clone(&created_sensors),
            }),
        );
        super::announce_device(
            &mut hub,
            "0xAA".into(),
            "sensor".into(),
            Some("ACME".into()),
            Some("model-typed".into()),
        )
        .await;

        let sensors = created_sensors.lock().unwrap();
        assert_eq!(sensors.len(), 0, "no new sensors when they already exist");
    }

    #[tokio::test]
    async fn no_sensors_provisioned_when_type_unresolved() {
        let created_sensors = Arc::new(Mutex::new(vec![]));
        let repo = MockDeviceRepo {
            preset: None,
            created: Arc::new(Mutex::new(vec![])),
            updated: Arc::new(Mutex::new(vec![])),
        };
        let mut hub = build_hub_full(
            Box::new(StubDeviceTypeRepo { hit: None }),
            Box::new(repo),
            Box::new(MockSensorRepo {
                existing: vec![],
                created: Arc::clone(&created_sensors),
            }),
        );
        super::announce_device(
            &mut hub,
            "0xBB".into(),
            "unknown".into(),
            Some("UNKNOWN".into()),
            Some("nope".into()),
        )
        .await;

        let sensors = created_sensors.lock().unwrap();
        assert_eq!(sensors.len(), 0, "no sensors when type is unresolved");
    }
}

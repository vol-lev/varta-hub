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

    // device_type base (lowest priority) -> device -> sensor (highest)
    let type_base_tags = device
        .device_type_id()
        .and_then(|type_id| ctx.state.device_types.get(&type_id))
        .and_then(|dt| dt.base_metadata())
        .map(|m| m.tags().clone())
        .unwrap_or_default();

    let mut effective_tags = type_base_tags;
    effective_tags.extend(device.metadata().tags().clone());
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

    // device_type base (lowest priority) -> device -> sensor (highest)
    let type_base_tags = device
        .device_type_id()
        .and_then(|type_id| ctx.state.device_types.get(&type_id))
        .and_then(|dt| dt.base_metadata())
        .map(|m| m.tags().clone())
        .unwrap_or_default();

    let mut effective_tags = type_base_tags;
    effective_tags.extend(device.metadata().tags().clone());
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

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;

    use crate::error::DomainResult;
    use crate::models::device::{
        CreateDevice, Device, DeviceAddress, DeviceId, DeviceName, UpdateDevice,
    };
    use crate::models::device_type::{
        CreateDeviceType, DeviceType, DeviceTypeId, DeviceTypeName, ModelId, UpdateDeviceType,
        Vendor,
    };
    use crate::models::measurement::{
        CreateMeasurement, Measurement, MeasurementDetail, TelemetryFilter,
    };
    use crate::models::metadata::{MetaValueId, Metadata};
    use crate::models::metric::MetricId;
    use crate::models::sensor::{CreateSensor, Sensor, SensorId, UpdateSensor};
    use crate::ports::device_repository::DeviceRepository;
    use crate::ports::device_type_repository::DeviceTypeRepository;
    use crate::ports::measurement_repository::MeasurementRepository;
    use crate::ports::metadata_repository::MetadataRepository;
    use crate::ports::sensor_repository::SensorRepository;
    use crate::services::{ServiceContainer, ServiceContext};

    fn tags(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    fn meta(id: i64, t: HashMap<String, String>) -> Metadata {
        Metadata::new(MetaValueId::new(id), t)
    }

    fn make_device(type_id: Option<i64>, device_tags: HashMap<String, String>) -> Device {
        Device::new(
            DeviceId::new(1),
            DeviceName::new("dev".to_string()),
            type_id.map(DeviceTypeId::new),
            None,
            true,
            meta(1, device_tags),
        )
    }

    fn make_device_type_with_meta(
        id: i64,
        base_tags: Option<HashMap<String, String>>,
    ) -> DeviceType {
        DeviceType::new(
            DeviceTypeId::new(id),
            Vendor::new("Acme".to_string()),
            DeviceTypeName::new("Type".to_string()),
            vec![],
            base_tags.map(|t| meta(0, t)),
            None,
        )
    }

    // Tracks the last tags passed to upsert and returns Metadata with those real tags.
    struct TrackingMetadataRepo {
        last: Arc<Mutex<HashMap<String, String>>>,
        next_id: Arc<Mutex<i64>>,
    }

    #[async_trait]
    impl MetadataRepository for TrackingMetadataRepo {
        async fn get_by_id(&self, id: MetaValueId) -> DomainResult<Metadata> {
            Ok(meta(id.into_inner(), HashMap::new()))
        }
        async fn upsert(&self, t: &HashMap<String, String>) -> DomainResult<Metadata> {
            let mut id_guard = self.next_id.lock().unwrap();
            let id = *id_guard;
            *id_guard += 1;
            *self.last.lock().unwrap() = t.clone();
            Ok(meta(id, t.clone()))
        }
    }

    struct FixedDeviceRepo {
        device: Device,
    }

    #[async_trait]
    impl DeviceRepository for FixedDeviceRepo {
        async fn get_all(&self) -> DomainResult<Vec<Device>> {
            Ok(vec![])
        }
        async fn get_by_id(&self, _: DeviceId) -> DomainResult<Device> {
            Ok(self.device.clone())
        }
        async fn get_by_device_address(&self, _: &DeviceAddress) -> DomainResult<Option<Device>> {
            Ok(None)
        }
        async fn create(&self, _: &CreateDevice) -> DomainResult<Device> {
            unreachable!()
        }
        async fn update(&self, _: &UpdateDevice) -> DomainResult<Device> {
            unreachable!()
        }
        async fn delete(&self, _: DeviceId) -> DomainResult<u64> {
            unreachable!()
        }
    }

    // Returns a sensor with effective_metadata cloned from the create input.
    struct CapturingSensorRepo {
        created: Arc<Mutex<Vec<CreateSensor>>>,
    }

    #[async_trait]
    impl SensorRepository for CapturingSensorRepo {
        async fn get_all(&self) -> DomainResult<Vec<Sensor>> {
            Ok(vec![])
        }
        async fn get_by_id(&self, _: SensorId) -> DomainResult<Sensor> {
            unreachable!()
        }
        async fn get_by_device(&self, _: DeviceId) -> DomainResult<Vec<Sensor>> {
            Ok(vec![])
        }
        async fn create(&self, input: &CreateSensor) -> DomainResult<Sensor> {
            let s = Sensor::new(
                SensorId::new(1),
                input.device_id,
                input.key.clone(),
                input.sensor_name.clone(),
                input.metric_id,
                input.metadata.clone(),
                input.effective_metadata.clone(),
            );
            self.created.lock().unwrap().push(input.clone());
            Ok(s)
        }
        async fn update(&self, input: &UpdateSensor) -> DomainResult<Sensor> {
            Ok(Sensor::new(
                input.id,
                input.device_id,
                input.key.clone(),
                input.sensor_name.clone(),
                input.metric_id,
                input.metadata.clone(),
                input.effective_metadata.clone(),
            ))
        }
        async fn delete(&self, _: SensorId) -> DomainResult<u64> {
            unreachable!()
        }
    }

    struct StubDeviceTypeRepo;

    #[async_trait]
    impl DeviceTypeRepository for StubDeviceTypeRepo {
        async fn get_all(&self) -> DomainResult<Vec<DeviceType>> {
            Ok(vec![])
        }
        async fn get_by_id(&self, id: DeviceTypeId) -> DomainResult<DeviceType> {
            Err(crate::error::DomainError::NotFound {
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
            Ok(None)
        }
    }

    struct StubMeasurementRepo;

    #[async_trait]
    impl MeasurementRepository for StubMeasurementRepo {
        async fn insert(&self, _: &CreateMeasurement) -> DomainResult<u64> {
            Ok(0)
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
        async fn query_detail(&self, _: &TelemetryFilter) -> DomainResult<Vec<MeasurementDetail>> {
            Ok(vec![])
        }
    }

    fn build_ctx(
        device: Device,
        device_type_opt: Option<DeviceType>,
        tracker: Arc<Mutex<HashMap<String, String>>>,
    ) -> ServiceContext {
        let meta_repo = TrackingMetadataRepo {
            last: Arc::clone(&tracker),
            next_id: Arc::new(Mutex::new(1)),
        };
        let mut ctx = ServiceContext::new(ServiceContainer::new(
            Box::new(StubDeviceTypeRepo),
            Box::new(FixedDeviceRepo { device }),
            Box::new(CapturingSensorRepo {
                created: Arc::new(Mutex::new(vec![])),
            }),
            Box::new(meta_repo),
            Box::new(StubMeasurementRepo),
        ));
        if let Some(dt) = device_type_opt {
            ctx.state.device_types.insert(dt.id(), dt);
        }
        ctx
    }

    #[tokio::test]
    async fn all_three_levels_merged() {
        let dt = make_device_type_with_meta(10, Some(tags(&[("env", "prod")])));
        let device = make_device(Some(10), tags(&[("zone", "kitchen")]));
        let tracker = Arc::new(Mutex::new(HashMap::new()));
        let mut ctx = build_ctx(device, Some(dt), Arc::clone(&tracker));

        let result = super::create(
            &mut ctx,
            DeviceId::new(1),
            "temp".to_string(),
            None,
            MetricId::new(1),
            Some(tags(&[("channel", "temp")])),
        )
        .await
        .unwrap();

        let effective = result.effective_metadata().tags();
        assert_eq!(effective.get("env").map(String::as_str), Some("prod"));
        assert_eq!(effective.get("zone").map(String::as_str), Some("kitchen"));
        assert_eq!(effective.get("channel").map(String::as_str), Some("temp"));
    }

    #[tokio::test]
    async fn sensor_wins_over_device_and_type() {
        let dt = make_device_type_with_meta(10, Some(tags(&[("loc", "type-val")])));
        let device = make_device(Some(10), tags(&[("loc", "device-val")]));
        let tracker = Arc::new(Mutex::new(HashMap::new()));
        let mut ctx = build_ctx(device, Some(dt), Arc::clone(&tracker));

        let result = super::create(
            &mut ctx,
            DeviceId::new(1),
            "s".to_string(),
            None,
            MetricId::new(1),
            Some(tags(&[("loc", "sensor-val")])),
        )
        .await
        .unwrap();

        assert_eq!(
            result
                .effective_metadata()
                .tags()
                .get("loc")
                .map(String::as_str),
            Some("sensor-val")
        );
    }

    #[tokio::test]
    async fn device_wins_over_device_type() {
        let dt = make_device_type_with_meta(10, Some(tags(&[("env", "staging")])));
        let device = make_device(Some(10), tags(&[("env", "prod")]));
        let tracker = Arc::new(Mutex::new(HashMap::new()));
        let mut ctx = build_ctx(device, Some(dt), Arc::clone(&tracker));

        let result = super::create(
            &mut ctx,
            DeviceId::new(1),
            "s".to_string(),
            None,
            MetricId::new(1),
            None,
        )
        .await
        .unwrap();

        assert_eq!(
            result
                .effective_metadata()
                .tags()
                .get("env")
                .map(String::as_str),
            Some("prod")
        );
    }

    #[tokio::test]
    async fn no_device_type_metadata_is_empty() {
        // device_type in state but base_metadata = None -> only device + sensor contribute
        let dt = make_device_type_with_meta(10, None);
        let device = make_device(Some(10), tags(&[("zone", "kitchen")]));
        let tracker = Arc::new(Mutex::new(HashMap::new()));
        let mut ctx = build_ctx(device, Some(dt), Arc::clone(&tracker));

        let result = super::create(
            &mut ctx,
            DeviceId::new(1),
            "s".to_string(),
            None,
            MetricId::new(1),
            Some(tags(&[("channel", "temp")])),
        )
        .await
        .unwrap();

        let effective = result.effective_metadata().tags();
        assert!(
            !effective.contains_key("env"),
            "type base should contribute nothing"
        );
        assert_eq!(effective.get("zone").map(String::as_str), Some("kitchen"));
        assert_eq!(effective.get("channel").map(String::as_str), Some("temp"));
    }

    #[tokio::test]
    async fn no_device_type_in_state_is_empty() {
        // device references a type_id not loaded in state -> treated as empty base
        let device = make_device(Some(99), tags(&[("zone", "hall")]));
        let tracker = Arc::new(Mutex::new(HashMap::new()));
        let mut ctx = build_ctx(device, None, Arc::clone(&tracker));

        let result = super::create(
            &mut ctx,
            DeviceId::new(1),
            "s".to_string(),
            None,
            MetricId::new(1),
            Some(tags(&[("channel", "motion")])),
        )
        .await
        .unwrap();

        let effective = result.effective_metadata().tags();
        assert!(
            !effective.contains_key("env"),
            "missing type should contribute nothing"
        );
        assert_eq!(effective.get("zone").map(String::as_str), Some("hall"));
        assert_eq!(effective.get("channel").map(String::as_str), Some("motion"));
    }

    #[tokio::test]
    async fn none_sensor_metadata_is_empty() {
        // metadata_tags = None -> effective = device_type + device only
        let dt = make_device_type_with_meta(10, Some(tags(&[("env", "prod")])));
        let device = make_device(Some(10), tags(&[("zone", "kitchen")]));
        let tracker = Arc::new(Mutex::new(HashMap::new()));
        let mut ctx = build_ctx(device, Some(dt), Arc::clone(&tracker));

        let result = super::create(
            &mut ctx,
            DeviceId::new(1),
            "s".to_string(),
            None,
            MetricId::new(1),
            None,
        )
        .await
        .unwrap();

        let effective = result.effective_metadata().tags();
        assert_eq!(effective.get("env").map(String::as_str), Some("prod"));
        assert_eq!(effective.get("zone").map(String::as_str), Some("kitchen"));
        assert!(!effective.contains_key("channel"));
    }

    #[tokio::test]
    async fn empty_device_metadata_is_empty() {
        // device has no tags -> effective = device_type + sensor
        let dt = make_device_type_with_meta(10, Some(tags(&[("env", "prod")])));
        let device = make_device(Some(10), tags(&[]));
        let tracker = Arc::new(Mutex::new(HashMap::new()));
        let mut ctx = build_ctx(device, Some(dt), Arc::clone(&tracker));

        let result = super::create(
            &mut ctx,
            DeviceId::new(1),
            "s".to_string(),
            None,
            MetricId::new(1),
            Some(tags(&[("channel", "temp")])),
        )
        .await
        .unwrap();

        let effective = result.effective_metadata().tags();
        assert_eq!(effective.get("env").map(String::as_str), Some("prod"));
        assert!(!effective.contains_key("zone"), "device has no tags");
        assert_eq!(effective.get("channel").map(String::as_str), Some("temp"));
    }
}

use std::collections::HashMap;

use chrono::Utc;
use tracing::{error, info, warn};

use super::hub_state::HubState;
use crate::error::{DomainError, DomainResult};
use crate::models::device::{CreateDevice, Device, DeviceAggregate, DeviceId, UpdateDevice};
use crate::models::device_type::{
    CreateDeviceType, DeviceType, DeviceTypeId, SensorKey, UpdateDeviceType,
};
use crate::models::metric::MetricId;
use crate::models::sensor::{CreateSensor, Sensor, SensorId, UpdateSensor};
use crate::models::snapshot::{SensorSnapshot, SystemInstant};
use crate::models::value::SensorValue;
use crate::ports::device_repository::DeviceRepository;
use crate::ports::device_type_repository::DeviceTypeRepository;
use crate::ports::metadata_repository::MetadataRepository;
use crate::ports::sensor_repository::SensorRepository;

pub struct HubService {
    state: HubState,
    device_type_repo: Box<dyn DeviceTypeRepository>,
    device_repo: Box<dyn DeviceRepository>,
    sensor_repo: Box<dyn SensorRepository>,
    metadata_repo: Box<dyn MetadataRepository>,
}

impl HubService {
    pub fn new(
        device_type_repo: Box<dyn DeviceTypeRepository>,
        device_repo: Box<dyn DeviceRepository>,
        sensor_repo: Box<dyn SensorRepository>,
        metadata_repo: Box<dyn MetadataRepository>,
    ) -> Self {
        Self {
            state: HubState::new(),
            device_type_repo,
            device_repo,
            sensor_repo,
            metadata_repo,
        }
    }

    pub fn state(&self) -> &HubState {
        &self.state
    }

    // ── Startup ──────────────────────────────────────────────────────────

    pub async fn load_from_db(&mut self) {
        match self.device_type_repo.get_all().await {
            Ok(types) => {
                for dt in types {
                    self.state.device_types.insert(dt.id(), dt);
                }
            }
            Err(e) => error!("Failed to load device types from DB: {e}"),
        }

        match self.device_repo.get_all().await {
            Ok(devices) => {
                for device in devices {
                    if !device.is_active() {
                        if let Some(addr) = device.device_address() {
                            self.state.quarantine.insert(addr.to_string(), device.id());
                        }
                        continue;
                    }

                    let device_id = device.id();
                    let name = device.name().to_string();

                    match self.sensor_repo.get_by_device(device_id).await {
                        Ok(sensors) => {
                            let mut key_map: HashMap<SensorKey, _> = HashMap::new();
                            for s in &sensors {
                                key_map.insert(s.key().clone(), s.id());
                            }
                            self.state.sensor_lookup.insert(name.clone(), key_map);
                            self.state
                                .devices
                                .insert(name, DeviceAggregate::new(device, sensors));
                        }
                        Err(e) => error!("Failed to load sensors for device {device_id:?}: {e}"),
                    }
                }
            }
            Err(e) => error!("Failed to load devices from DB: {e}"),
        }
    }

    // ── Device Types ─────────────────────────────────────────────────────

    pub fn list_device_types(&self) -> Vec<DeviceType> {
        self.state.device_types.values().cloned().collect()
    }

    pub fn get_device_type(&self, id: DeviceTypeId) -> DomainResult<DeviceType> {
        self.state
            .device_types
            .get(&id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound {
                entity: "DeviceType",
                id: id.into_inner().to_string(),
            })
    }

    pub async fn register_device_type(
        &mut self,
        input: CreateDeviceType,
    ) -> DomainResult<DeviceType> {
        let name_str = input.name.clone().into_inner();
        let existing = self
            .state
            .device_types
            .values()
            .any(|dt| dt.name().clone().into_inner() == name_str);
        if existing {
            return Err(DomainError::Duplicate {
                entity: "DeviceType",
                id: name_str,
            });
        }
        let dt = self.device_type_repo.create(&input).await?;
        self.state.device_types.insert(dt.id(), dt.clone());
        Ok(dt)
    }

    pub async fn update_device_type(
        &mut self,
        input: UpdateDeviceType,
    ) -> DomainResult<DeviceType> {
        let id = input.id;
        let updated = self.device_type_repo.update(&input).await?;
        self.state.device_types.insert(id, updated.clone());
        Ok(updated)
    }

    pub async fn delete_device_type(&mut self, id: DeviceTypeId) -> DomainResult<()> {
        let rows = self.device_type_repo.delete(id).await?;
        if rows == 0 {
            return Err(DomainError::NotFound {
                entity: "DeviceType",
                id: id.into_inner().to_string(),
            });
        }
        self.state.device_types.remove(&id);
        Ok(())
    }

    // ── Devices ──────────────────────────────────────────────────────────

    pub async fn list_devices(&self) -> DomainResult<Vec<Device>> {
        self.device_repo.get_all().await
    }

    pub async fn get_device(&self, id: DeviceId) -> DomainResult<Device> {
        self.device_repo.get_by_id(id).await
    }

    pub async fn register_device(
        &mut self,
        device_type_id: DeviceTypeId,
        device_name: String,
        metadata_tags: HashMap<String, String>,
    ) -> DomainResult<DeviceAggregate> {
        if self.state.devices.contains_key(&device_name) {
            return Err(DomainError::Duplicate {
                entity: "Device",
                id: device_name,
            });
        }

        let device_type = self
            .state
            .device_types
            .get(&device_type_id)
            .ok_or_else(|| DomainError::NotFound {
                entity: "DeviceType",
                id: device_type_id.into_inner().to_string(),
            })?
            .clone();

        let device_metadata = self.metadata_repo.upsert(&metadata_tags).await?;

        let device = self
            .device_repo
            .create(&CreateDevice {
                name: device_name.clone(),
                device_type_id: Some(device_type_id),
                device_address: None,
                is_active: true,
                metadata: device_metadata.clone(),
            })
            .await?;

        let mut sensors = Vec::new();
        let mut key_map = HashMap::new();

        for sensor_def in device_type.definition() {
            let mut sensor_tags = device_type
                .base_metadata()
                .map(|m| m.tags().clone())
                .unwrap_or_default();
            sensor_tags.extend(device_metadata.tags().clone());
            sensor_tags.extend(sensor_def.tags().clone());

            let effective_metadata = self.metadata_repo.upsert(&sensor_tags).await?;
            let metric_id = sensor_def.metric().id();

            let sensor = self
                .sensor_repo
                .create(&CreateSensor {
                    device_id: device.id(),
                    key: sensor_def.key().clone(),
                    sensor_name: Some(sensor_def.key().clone().into_inner()),
                    metric_id,
                    metadata: None,
                    effective_metadata,
                })
                .await?;

            key_map.insert(sensor.key().clone(), sensor.id());
            sensors.push(sensor);
        }

        let aggregate = DeviceAggregate::new(device, sensors);
        self.state
            .devices
            .insert(device_name.clone(), aggregate.clone());
        self.state.sensor_lookup.insert(device_name, key_map);
        Ok(aggregate)
    }

    pub async fn update_device(
        &mut self,
        id: DeviceId,
        name: String,
        device_type_id: Option<DeviceTypeId>,
        device_address: Option<String>,
        is_active: bool,
        metadata_tags: HashMap<String, String>,
    ) -> DomainResult<Device> {
        let old_name = self.state.devices.iter().find_map(|(key, agg)| {
            if agg.device().id() == id {
                Some(key.clone())
            } else {
                None
            }
        });

        let metadata = self.metadata_repo.upsert(&metadata_tags).await?;
        let updated = self
            .device_repo
            .update(&UpdateDevice {
                id,
                name: name.clone(),
                device_type_id,
                device_address,
                is_active,
                metadata,
            })
            .await?;

        if let Some(old_name) = old_name {
            let sensors = self
                .state
                .devices
                .remove(&old_name)
                .map(|agg| agg.sensors().clone())
                .unwrap_or_default();
            self.state
                .devices
                .insert(name.clone(), DeviceAggregate::new(updated.clone(), sensors));

            if let Some(sensor_map) = self.state.sensor_lookup.remove(&old_name) {
                self.state.sensor_lookup.insert(name, sensor_map);
            }
        }

        Ok(updated)
    }

    pub async fn delete_device(&mut self, id: DeviceId) -> DomainResult<()> {
        let rows = self.device_repo.delete(id).await?;
        if rows == 0 {
            return Err(DomainError::NotFound {
                entity: "Device",
                id: id.into_inner().to_string(),
            });
        }

        let key_to_remove = self.state.devices.iter().find_map(|(key, agg)| {
            if agg.device().id() == id {
                Some(key.clone())
            } else {
                None
            }
        });

        if let Some(key) = key_to_remove {
            self.state.devices.remove(&key);
            self.state.sensor_lookup.remove(&key);
        }
        self.state
            .quarantine
            .retain(|_, device_id| *device_id != id);

        Ok(())
    }

    // ── Sensors ──────────────────────────────────────────────────────────

    pub async fn get_sensors_for_device(&self, device_id: DeviceId) -> DomainResult<Vec<Sensor>> {
        self.sensor_repo.get_by_device(device_id).await
    }

    pub async fn create_sensor(
        &mut self,
        device_id: DeviceId,
        key: String,
        sensor_name: Option<String>,
        metric_id: MetricId,
        metadata_tags: Option<HashMap<String, String>>,
    ) -> DomainResult<Sensor> {
        let device = self.device_repo.get_by_id(device_id).await?;

        let sensor_metadata = match metadata_tags {
            Some(tags) => Some(self.metadata_repo.upsert(&tags).await?),
            None => None,
        };

        let mut effective_tags = device.metadata().tags().clone();
        if let Some(meta) = &sensor_metadata {
            effective_tags.extend(meta.tags().clone());
        }
        let effective_metadata = self.metadata_repo.upsert(&effective_tags).await?;

        let sensor = self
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

        if let Some(map) = self.state.sensor_lookup.get_mut(device.name()) {
            map.insert(SensorKey::new(key), sensor.id());
        }

        Ok(sensor)
    }

    pub async fn get_sensor(&self, id: SensorId) -> DomainResult<Sensor> {
        self.sensor_repo.get_by_id(id).await
    }

    pub async fn update_sensor(
        &mut self,
        id: SensorId,
        key: String,
        sensor_name: Option<String>,
        metric_id: MetricId,
        metadata_tags: Option<HashMap<String, String>>,
    ) -> DomainResult<Sensor> {
        let existing = self.sensor_repo.get_by_id(id).await?;
        let device = self.device_repo.get_by_id(existing.device_id()).await?;

        let sensor_metadata = match metadata_tags {
            Some(tags) => Some(self.metadata_repo.upsert(&tags).await?),
            None => None,
        };

        let mut effective_tags = device.metadata().tags().clone();
        if let Some(meta) = &sensor_metadata {
            effective_tags.extend(meta.tags().clone());
        }
        let effective_metadata = self.metadata_repo.upsert(&effective_tags).await?;

        let updated = self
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

        if let Some(map) = self.state.sensor_lookup.get_mut(device.name()) {
            map.remove(existing.key());
            map.insert(SensorKey::new(key), updated.id());
        }

        Ok(updated)
    }

    pub async fn create_device(
        &mut self,
        name: String,
        device_type_id: Option<DeviceTypeId>,
        device_address: Option<String>,
        is_active: bool,
        metadata_tags: HashMap<String, String>,
    ) -> DomainResult<Device> {
        let metadata = self.metadata_repo.upsert(&metadata_tags).await?;
        let device = self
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
            self.state
                .devices
                .insert(name.clone(), DeviceAggregate::new(device.clone(), vec![]));
            self.state.sensor_lookup.insert(name, HashMap::new());
        }
        Ok(device)
    }

    pub async fn list_sensors(&self) -> DomainResult<Vec<Sensor>> {
        self.sensor_repo.get_all().await
    }

    pub async fn delete_sensor(&mut self, id: SensorId) -> DomainResult<()> {
        let sensor = self.sensor_repo.get_by_id(id).await?;
        let device = self.device_repo.get_by_id(sensor.device_id()).await?;

        let rows = self.sensor_repo.delete(id).await?;
        if rows == 0 {
            return Err(DomainError::NotFound {
                entity: "Sensor",
                id: id.into_inner().to_string(),
            });
        }

        if let Some(map) = self.state.sensor_lookup.get_mut(device.name()) {
            map.remove(sensor.key());
        }

        Ok(())
    }

    // ── MQTT hot path ────────────────────────────────────────────────────

    pub async fn announce_device(&mut self, device_address: String, friendly_name: String) {
        if self.state.quarantine.contains_key(&device_address) {
            return;
        }

        match self
            .device_repo
            .get_by_device_address(&device_address)
            .await
        {
            Ok(Some(device)) => {
                if device.is_active() {
                    return;
                }
                self.state.quarantine.insert(device_address, device.id());
            }
            Ok(None) => {
                let tags = HashMap::new();
                let metadata = match self.metadata_repo.upsert(&tags).await {
                    Ok(m) => m,
                    Err(e) => {
                        error!(
                            "AnnounceDevice: failed to upsert metadata for {device_address}: {e}"
                        );
                        return;
                    }
                };
                match self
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
                        self.state.quarantine.insert(device_address, device.id());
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

    pub fn update_sensor_value(
        &mut self,
        device_name: &str,
        sensor_key: &SensorKey,
        value: SensorValue,
    ) {
        let Some(key_map) = self.state.sensor_lookup.get(device_name) else {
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
        self.state.instant.update_reading(snapshot);
    }

    pub fn snapshot(&self) -> &SystemInstant {
        &self.state.instant
    }
}

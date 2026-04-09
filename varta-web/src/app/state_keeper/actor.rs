use std::collections::HashMap;

use chrono::Utc;
use tokio::sync::mpsc;
use tracing::{error, info, warn};
use varta_domain::error::DomainError;
use varta_domain::models::device::{CreateDevice, Device, DeviceAggregate, DeviceId, UpdateDevice};
use varta_domain::models::device_type::{
    CreateDeviceType, DeviceType, DeviceTypeId, SensorKey, UpdateDeviceType,
};
use varta_domain::models::metric::MetricId;
use varta_domain::models::sensor::{CreateSensor, Sensor, SensorId, UpdateSensor};
use varta_domain::models::snapshot::SensorSnapshot;
use varta_domain::ports::device_repository::DeviceRepository;
use varta_domain::ports::device_type_repository::DeviceTypeRepository;
use varta_domain::ports::metadata_repository::MetadataRepository;
use varta_domain::ports::sensor_repository::SensorRepository;

use super::messages::{Command, StateError};
use super::state::HubState;

pub struct StateKeeper {
    pub(super) rx: mpsc::Receiver<Command>,
    pub(super) state: HubState,
    pub(super) device_type_repo: Box<dyn DeviceTypeRepository>,
    pub(super) device_repo: Box<dyn DeviceRepository>,
    pub(super) sensor_repo: Box<dyn SensorRepository>,
    pub(super) metadata_repo: Box<dyn MetadataRepository>,
}

impl StateKeeper {
    pub async fn run(mut self) {
        self.load_from_db().await;
        info!(
            "StateKeeper ready: {} device types, {} devices, {} quarantined",
            self.state.device_types.len(),
            self.state.devices.len(),
            self.state.quarantine.len(),
        );
        while let Some(cmd) = self.rx.recv().await {
            self.handle(cmd).await;
        }
    }

    async fn load_from_db(&mut self) {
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

    async fn handle(&mut self, cmd: Command) {
        match cmd {
            Command::ListDeviceTypes { reply } => {
                let result = self.do_list_device_types().await;
                let _ = reply.send(result);
            }
            Command::GetDeviceType { id, reply } => {
                let result = self.do_get_device_type(id).await;
                let _ = reply.send(result);
            }
            Command::RegisterDeviceType { device_type, reply } => {
                let result = self.do_register_device_type(device_type).await;
                let _ = reply.send(result);
            }
            Command::UpdateDeviceType { input, reply } => {
                let result = self.do_update_device_type(input).await;
                let _ = reply.send(result);
            }
            Command::DeleteDeviceType { id, reply } => {
                let result = self.do_delete_device_type(id).await;
                let _ = reply.send(result);
            }
            Command::ListDevices { reply } => {
                let result = self.do_list_devices().await;
                let _ = reply.send(result);
            }
            Command::GetDevice { id, reply } => {
                let result = self.do_get_device(id).await;
                let _ = reply.send(result);
            }
            Command::RegisterDevice {
                device_type_id,
                device_name,
                metadata_tags,
                reply,
            } => {
                let result = self
                    .do_register_device(device_type_id, device_name, metadata_tags)
                    .await;
                let _ = reply.send(result);
            }
            Command::UpdateDevice {
                id,
                name,
                device_type_id,
                device_address,
                is_active,
                metadata_tags,
                reply,
            } => {
                let result = self
                    .do_update_device(
                        id,
                        name,
                        device_type_id,
                        device_address,
                        is_active,
                        metadata_tags,
                    )
                    .await;
                let _ = reply.send(result);
            }
            Command::DeleteDevice { id, reply } => {
                let result = self.do_delete_device(id).await;
                let _ = reply.send(result);
            }
            Command::GetSensorsForDevice { device_id, reply } => {
                let result = self.do_get_sensors_for_device(device_id).await;
                let _ = reply.send(result);
            }
            Command::CreateSensor {
                device_id,
                key,
                sensor_name,
                metric_id,
                metadata_tags,
                reply,
            } => {
                let result = self
                    .do_create_sensor(device_id, key, sensor_name, metric_id, metadata_tags)
                    .await;
                let _ = reply.send(result);
            }
            Command::GetSensor { id, reply } => {
                let result = self.do_get_sensor(id).await;
                let _ = reply.send(result);
            }
            Command::UpdateSensor {
                id,
                key,
                sensor_name,
                metric_id,
                metadata_tags,
                reply,
            } => {
                let result = self
                    .do_update_sensor(id, key, sensor_name, metric_id, metadata_tags)
                    .await;
                let _ = reply.send(result);
            }
            Command::DeleteSensor { id, reply } => {
                let result = self.do_delete_sensor(id).await;
                let _ = reply.send(result);
            }
            Command::AnnounceDevice {
                device_address,
                friendly_name,
            } => {
                self.do_announce_device(device_address, friendly_name).await;
            }
            Command::UpdateSensorValue {
                device_name,
                sensor_key,
                value,
            } => {
                self.do_update_sensor_value(&device_name, &sensor_key, value);
            }
            Command::GetSnapshot { reply } => {
                let _ = reply.send(self.state.instant.clone());
            }
        }
    }

    async fn do_list_device_types(&mut self) -> Result<Vec<DeviceType>, StateError> {
        Ok(self.state.device_types.values().cloned().collect())
    }

    async fn do_get_device_type(&mut self, id: DeviceTypeId) -> Result<DeviceType, StateError> {
        self.state
            .device_types
            .get(&id)
            .cloned()
            .ok_or_else(|| not_found("DeviceType", id.into_inner()))
    }

    async fn do_register_device_type(
        &mut self,
        input: CreateDeviceType,
    ) -> Result<DeviceType, StateError> {
        let name_str = input.name.clone().into_inner();
        let existing = self
            .state
            .device_types
            .values()
            .any(|dt| dt.name().clone().into_inner() == name_str);
        if existing {
            return Err(StateError::DuplicateDeviceType(name_str));
        }
        let dt = self.device_type_repo.create(&input).await?;
        self.state.device_types.insert(dt.id(), dt.clone());
        Ok(dt)
    }

    async fn do_update_device_type(&mut self, input: UpdateDeviceType) -> Result<DeviceType, StateError> {
        let id = input.id;
        let updated = self.device_type_repo.update(&input).await?;
        self.state.device_types.insert(id, updated.clone());
        Ok(updated)
    }

    async fn do_delete_device_type(&mut self, id: DeviceTypeId) -> Result<(), StateError> {
        let rows = self.device_type_repo.delete(id).await?;
        if rows == 0 {
            return Err(not_found("DeviceType", id.into_inner()));
        }
        self.state.device_types.remove(&id);
        Ok(())
    }

    async fn do_list_devices(&mut self) -> Result<Vec<Device>, StateError> {
        self.device_repo.get_all().await.map_err(Into::into)
    }

    async fn do_get_device(&mut self, id: DeviceId) -> Result<Device, StateError> {
        self.device_repo.get_by_id(id).await.map_err(Into::into)
    }

    async fn do_register_device(
        &mut self,
        device_type_id: DeviceTypeId,
        device_name: String,
        metadata_tags: HashMap<String, String>,
    ) -> Result<DeviceAggregate, StateError> {
        if self.state.devices.contains_key(&device_name) {
            return Err(StateError::DuplicateDevice(device_name));
        }

        let device_type = self
            .state
            .device_types
            .get(&device_type_id)
            .ok_or(StateError::UnknownDeviceType(device_type_id))?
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

    async fn do_update_device(
        &mut self,
        id: DeviceId,
        name: String,
        device_type_id: Option<DeviceTypeId>,
        device_address: Option<String>,
        is_active: bool,
        metadata_tags: HashMap<String, String>,
    ) -> Result<Device, StateError> {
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

    async fn do_delete_device(&mut self, id: DeviceId) -> Result<(), StateError> {
        let rows = self.device_repo.delete(id).await?;
        if rows == 0 {
            return Err(not_found("Device", id.into_inner()));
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
        self.state.quarantine.retain(|_, device_id| *device_id != id);

        Ok(())
    }

    async fn do_get_sensors_for_device(&mut self, device_id: DeviceId) -> Result<Vec<Sensor>, StateError> {
        self.sensor_repo
            .get_by_device(device_id)
            .await
            .map_err(Into::into)
    }

    async fn do_create_sensor(
        &mut self,
        device_id: DeviceId,
        key: String,
        sensor_name: Option<String>,
        metric_id: MetricId,
        metadata_tags: Option<HashMap<String, String>>,
    ) -> Result<Sensor, StateError> {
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

    async fn do_get_sensor(&mut self, id: SensorId) -> Result<Sensor, StateError> {
        self.sensor_repo.get_by_id(id).await.map_err(Into::into)
    }

    async fn do_update_sensor(
        &mut self,
        id: SensorId,
        key: String,
        sensor_name: Option<String>,
        metric_id: MetricId,
        metadata_tags: Option<HashMap<String, String>>,
    ) -> Result<Sensor, StateError> {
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

    async fn do_delete_sensor(&mut self, id: SensorId) -> Result<(), StateError> {
        let sensor = self.sensor_repo.get_by_id(id).await?;
        let device = self.device_repo.get_by_id(sensor.device_id()).await?;

        let rows = self.sensor_repo.delete(id).await?;
        if rows == 0 {
            return Err(not_found("Sensor", id.into_inner()));
        }

        if let Some(map) = self.state.sensor_lookup.get_mut(device.name()) {
            map.remove(sensor.key());
        }

        Ok(())
    }

    async fn do_announce_device(&mut self, device_address: String, friendly_name: String) {
        // Already in quarantine — skip
        if self.state.quarantine.contains_key(&device_address) {
            return;
        }

        // Check DB
        match self
            .device_repo
            .get_by_device_address(&device_address)
            .await
        {
            Ok(Some(device)) => {
                if device.is_active() {
                    // Already a live device — skip
                    return;
                }
                // Inactive but already in DB — add to quarantine index
                self.state.quarantine.insert(device_address, device.id());
            }
            Ok(None) => {
                // New device — create quarantined record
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

    fn do_update_sensor_value(
        &mut self,
        device_name: &str,
        sensor_key: &SensorKey,
        value: varta_domain::models::value::SensorValue,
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
}

fn not_found(entity: &'static str, id: i64) -> StateError {
    StateError::Domain(DomainError::NotFound {
        entity,
        id: id.to_string(),
    })
}

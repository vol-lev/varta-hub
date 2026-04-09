use std::collections::HashMap;

use chrono::Utc;
use tokio::sync::mpsc;
use tracing::{error, info, warn};
use varta_domain::models::device::{CreateDevice, DeviceAggregate};
use varta_domain::models::device_type::{DeviceTypeId, SensorKey};
use varta_domain::models::sensor::CreateSensor;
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
                    let name = device
                        .metadata()
                        .tags()
                        .get("name")
                        .cloned()
                        .unwrap_or_else(|| device_id.into_inner().to_string());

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
            Command::RegisterDeviceType { device_type, reply } => {
                let result = self.do_register_device_type(device_type).await;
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

    async fn do_register_device_type(
        &mut self,
        input: varta_domain::models::device_type::CreateDeviceType,
    ) -> Result<varta_domain::models::device_type::DeviceType, StateError> {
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

    async fn do_register_device(
        &mut self,
        device_type_id: DeviceTypeId,
        device_name: String,
        mut metadata_tags: HashMap<String, String>,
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

        metadata_tags.insert("name".to_string(), device_name.clone());
        let device_metadata = self.metadata_repo.upsert(&metadata_tags).await?;

        let device = self
            .device_repo
            .create(&CreateDevice {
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
                let mut tags = HashMap::new();
                tags.insert("name".to_string(), friendly_name);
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

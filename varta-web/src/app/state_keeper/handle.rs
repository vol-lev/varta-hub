use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use parking_lot::RwLock;

use tokio::sync::{mpsc, oneshot};
use varta_domain::error::DomainError;
use varta_domain::models::device::{Device, DeviceAddress, DeviceAggregate, DeviceId, DeviceName};
use varta_domain::models::device_type::{
    CreateDeviceType, DeviceType, DeviceTypeId, ModelId, SensorKey, UpdateDeviceType, Vendor,
};
use varta_domain::models::metric::MetricId;
use varta_domain::models::sensor::{Sensor, SensorId, SensorName};
use varta_domain::models::snapshot::SystemInstant;
use varta_domain::models::value::SensorValue;
use varta_domain::ports::device_repository::DeviceRepository;
use varta_domain::ports::device_type_repository::DeviceTypeRepository;
use varta_domain::ports::measurement_repository::MeasurementRepository;
use varta_domain::ports::metadata_repository::MetadataRepository;
use varta_domain::ports::sensor_repository::SensorRepository;
use varta_domain::services::{ServiceContainer, ServiceContext};

use super::actor::StateKeeper;
use super::messages::{Command, StateError};

#[derive(Clone)]
pub struct StateHandle {
    tx: mpsc::Sender<Command>,
    // friendly names of currently active devices; kept in sync by mutation methods
    active_devices: Arc<RwLock<HashSet<String>>>,
}

impl StateHandle {
    pub fn new(
        buffer: usize,
        device_type_repo: Box<dyn DeviceTypeRepository>,
        device_repo: Box<dyn DeviceRepository>,
        sensor_repo: Box<dyn SensorRepository>,
        metadata_repo: Box<dyn MetadataRepository>,
        measurement_repo: Box<dyn MeasurementRepository>,
    ) -> (StateHandle, StateKeeper) {
        let (tx, rx) = mpsc::channel(buffer);
        let ctx = ServiceContext::new(ServiceContainer::new(
            device_type_repo,
            device_repo,
            sensor_repo,
            metadata_repo,
            measurement_repo,
        ));
        let keeper = StateKeeper { rx, ctx };
        (
            StateHandle {
                tx,
                active_devices: Arc::new(RwLock::new(HashSet::new())),
            },
            keeper,
        )
    }

    /// Seeds the active-device set from the DB. Call this once at startup
    /// before any telemetry subscriptions are open.
    pub async fn seed_active_devices(
        &self,
        repo: &dyn DeviceRepository,
    ) -> Result<(), DomainError> {
        let devices = repo.get_all().await?;
        let mut set = self.active_devices.write();
        set.clear();
        for d in devices {
            if d.is_active() {
                set.insert(d.name().to_string());
            }
        }
        Ok(())
    }

    /// Sync check used on the telemetry hot path.
    pub fn is_active_device(&self, friendly_name: &str) -> bool {
        self.active_devices.read().contains(friendly_name)
    }

    pub async fn register_device_type(
        &self,
        input: CreateDeviceType,
    ) -> Result<DeviceType, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::RegisterDeviceType {
                device_type: input,
                reply: tx,
            })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    pub async fn list_device_types(&self) -> Result<Vec<DeviceType>, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::ListDeviceTypes { reply: tx })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    pub async fn get_device_type(&self, id: DeviceTypeId) -> Result<DeviceType, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::GetDeviceType { id, reply: tx })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    pub async fn update_device_type(
        &self,
        input: UpdateDeviceType,
    ) -> Result<DeviceType, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::UpdateDeviceType { input, reply: tx })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    pub async fn delete_device_type(&self, id: DeviceTypeId) -> Result<(), StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::DeleteDeviceType { id, reply: tx })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    pub async fn register_device(
        &self,
        device_type_id: DeviceTypeId,
        device_name: String,
        metadata_tags: HashMap<String, String>,
    ) -> Result<DeviceAggregate, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::RegisterDevice {
                device_type_id,
                device_name: DeviceName::new(device_name),
                metadata_tags,
                reply: tx,
            })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    pub async fn list_devices(&self) -> Result<Vec<Device>, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::ListDevices { reply: tx })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    pub async fn get_device(&self, id: DeviceId) -> Result<Device, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::GetDevice { id, reply: tx })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    pub async fn update_device(
        &self,
        id: DeviceId,
        name: String,
        device_type_id: Option<DeviceTypeId>,
        device_address: Option<String>,
        is_active: bool,
        metadata_tags: HashMap<String, String>,
    ) -> Result<Device, StateError> {
        // Fetch old name so we can clean it up if it changed or became inactive.
        let old = self.get_device(id).await?;
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::UpdateDevice {
                id,
                name: DeviceName::new(name),
                device_type_id,
                device_address,
                is_active,
                metadata_tags,
                reply: tx,
            })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        let device = rx
            .await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)?;
        {
            let mut set = self.active_devices.write();
            set.remove(&old.name().to_string());
            if device.is_active() {
                set.insert(device.name().to_string());
            }
        }
        Ok(device)
    }

    pub async fn delete_device(&self, id: DeviceId) -> Result<(), StateError> {
        let old = self.get_device(id).await?;
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::DeleteDevice { id, reply: tx })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)?;
        self.active_devices
            .write()
            .remove(&old.name().to_string());
        Ok(())
    }

    pub async fn get_sensors_for_device(
        &self,
        device_id: DeviceId,
    ) -> Result<Vec<Sensor>, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::GetSensorsForDevice {
                device_id,
                reply: tx,
            })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    pub async fn create_device(
        &self,
        name: String,
        device_type_id: Option<DeviceTypeId>,
        device_address: Option<String>,
        is_active: bool,
        metadata_tags: HashMap<String, String>,
    ) -> Result<Device, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::CreateDevice {
                name: DeviceName::new(name),
                device_type_id,
                device_address,
                is_active,
                metadata_tags,
                reply: tx,
            })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        let device = rx
            .await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)?;
        if device.is_active() {
            self.active_devices
                .write()
                .insert(device.name().to_string());
        }
        Ok(device)
    }

    pub async fn list_sensors(&self) -> Result<Vec<Sensor>, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::ListSensors { reply: tx })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    pub async fn create_sensor(
        &self,
        device_id: DeviceId,
        key: String,
        sensor_name: Option<String>,
        metric_id: MetricId,
        metadata_tags: Option<HashMap<String, String>>,
    ) -> Result<Sensor, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::CreateSensor {
                device_id,
                key,
                sensor_name: sensor_name.map(SensorName::new),
                metric_id,
                metadata_tags,
                reply: tx,
            })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    pub async fn get_sensor(&self, id: SensorId) -> Result<Sensor, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::GetSensor { id, reply: tx })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    pub async fn update_sensor(
        &self,
        id: SensorId,
        key: String,
        sensor_name: Option<String>,
        metric_id: MetricId,
        metadata_tags: Option<HashMap<String, String>>,
    ) -> Result<Sensor, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::UpdateSensor {
                id,
                key,
                sensor_name: sensor_name.map(SensorName::new),
                metric_id,
                metadata_tags,
                reply: tx,
            })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    pub async fn delete_sensor(&self, id: SensorId) -> Result<(), StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::DeleteSensor { id, reply: tx })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await
            .map_err(|_| StateError::ChannelClosed)?
            .map_err(StateError::Domain)
    }

    /// Fire-and-forget - drops silently if buffer is full.
    pub fn announce_device(
        &self,
        device_address: DeviceAddress,
        friendly_name: DeviceName,
        vendor: Option<Vendor>,
        model_id: Option<ModelId>,
    ) {
        if self
            .tx
            .try_send(Command::AnnounceDevice {
                device_address,
                friendly_name,
                vendor,
                model_id,
            })
            .is_err()
        {
            tracing::warn!("state keeper channel full, command dropped");
        }
    }

    /// Fire-and-forget on the hot path - drops silently if buffer is full.
    pub fn update_sensor_value(
        &self,
        device_name: DeviceName,
        sensor_key: SensorKey,
        value: SensorValue,
    ) {
        if self
            .tx
            .try_send(Command::UpdateSensorValue {
                device_name,
                sensor_key,
                value,
            })
            .is_err()
        {
            tracing::warn!("state keeper channel full, command dropped");
        }
    }

    pub async fn restore_instant(&self, instant: SystemInstant) -> Result<(), StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::RestoreInstant { instant, reply: tx })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await.map_err(|_| StateError::ChannelClosed)
    }

    pub async fn get_snapshot(&self) -> Result<SystemInstant, StateError> {
        let (tx, rx) = oneshot::channel();
        self.tx
            .send(Command::GetSnapshot { reply: tx })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await.map_err(|_| StateError::ChannelClosed)
    }
}

use std::collections::HashMap;

use tokio::sync::{mpsc, oneshot};
use varta_domain::models::device::DeviceAggregate;
use varta_domain::models::device_type::{CreateDeviceType, DeviceType, DeviceTypeId, SensorKey};
use varta_domain::models::snapshot::SystemInstant;
use varta_domain::models::value::SensorValue;
use varta_domain::ports::device_repository::DeviceRepository;
use varta_domain::ports::device_type_repository::DeviceTypeRepository;
use varta_domain::ports::metadata_repository::MetadataRepository;
use varta_domain::ports::sensor_repository::SensorRepository;

use super::actor::StateKeeper;
use super::messages::{Command, StateError};
use super::state::HubState;

#[derive(Clone)]
pub struct StateHandle {
    tx: mpsc::Sender<Command>,
}

impl StateHandle {
    pub fn new(
        buffer: usize,
        device_type_repo: Box<dyn DeviceTypeRepository>,
        device_repo: Box<dyn DeviceRepository>,
        sensor_repo: Box<dyn SensorRepository>,
        metadata_repo: Box<dyn MetadataRepository>,
    ) -> (StateHandle, StateKeeper) {
        let (tx, rx) = mpsc::channel(buffer);
        let keeper = StateKeeper {
            rx,
            state: HubState::new(),
            device_type_repo,
            device_repo,
            sensor_repo,
            metadata_repo,
        };
        (StateHandle { tx }, keeper)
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
        rx.await.map_err(|_| StateError::ChannelClosed)?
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
                device_name,
                metadata_tags,
                reply: tx,
            })
            .await
            .map_err(|_| StateError::ChannelClosed)?;
        rx.await.map_err(|_| StateError::ChannelClosed)?
    }

    /// Fire-and-forget — drops silently if buffer is full.
    pub fn announce_device(&self, device_address: String, friendly_name: String) {
        let _ = self.tx.try_send(Command::AnnounceDevice {
            device_address,
            friendly_name,
        });
    }

    /// Fire-and-forget on the hot path — drops silently if buffer is full.
    pub fn update_sensor_value(
        &self,
        device_name: String,
        sensor_key: SensorKey,
        value: SensorValue,
    ) {
        let _ = self.tx.try_send(Command::UpdateSensorValue {
            device_name,
            sensor_key,
            value,
        });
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

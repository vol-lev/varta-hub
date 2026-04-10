use tokio::sync::mpsc;
use tracing::info;
use varta_domain::services::HubDomain;

use super::messages::Command;

pub struct StateKeeper {
    pub(super) rx: mpsc::Receiver<Command>,
    pub(super) service: HubDomain,
}

impl StateKeeper {
    pub async fn run(mut self) {
        self.service.load_from_db().await;
        let state = self.service.state();
        info!(
            "StateKeeper ready: {} device types, {} devices, {} quarantined",
            state.device_types().len(),
            state.devices().len(),
            state.quarantine().len(),
        );
        while let Some(cmd) = self.rx.recv().await {
            self.handle(cmd).await;
        }
    }

    async fn handle(&mut self, cmd: Command) {
        match cmd {
            // Device types
            Command::ListDeviceTypes { reply } => {
                let _ = reply.send(Ok(self.service.list_device_types()));
            }
            Command::GetDeviceType { id, reply } => {
                let _ = reply.send(self.service.get_device_type(id));
            }
            Command::RegisterDeviceType { device_type, reply } => {
                let _ = reply.send(self.service.register_device_type(device_type).await);
            }
            Command::UpdateDeviceType { input, reply } => {
                let _ = reply.send(self.service.update_device_type(input).await);
            }
            Command::DeleteDeviceType { id, reply } => {
                let _ = reply.send(self.service.delete_device_type(id).await);
            }

            // Devices
            Command::ListDevices { reply } => {
                let _ = reply.send(self.service.list_devices().await);
            }
            Command::GetDevice { id, reply } => {
                let _ = reply.send(self.service.get_device(id).await);
            }
            Command::RegisterDevice {
                device_type_id,
                device_name,
                metadata_tags,
                reply,
            } => {
                let _ = reply.send(
                    self.service
                        .register_device(device_type_id, device_name, metadata_tags)
                        .await,
                );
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
                let _ = reply.send(
                    self.service
                        .update_device(
                            id,
                            name,
                            device_type_id,
                            device_address,
                            is_active,
                            metadata_tags,
                        )
                        .await,
                );
            }
            Command::DeleteDevice { id, reply } => {
                let _ = reply.send(self.service.delete_device(id).await);
            }
            Command::GetSensorsForDevice { device_id, reply } => {
                let _ = reply.send(self.service.get_sensors_for_device(device_id).await);
            }
            Command::CreateDevice {
                name,
                device_type_id,
                device_address,
                is_active,
                metadata_tags,
                reply,
            } => {
                let _ = reply.send(
                    self.service
                        .create_device(
                            name,
                            device_type_id,
                            device_address,
                            is_active,
                            metadata_tags,
                        )
                        .await,
                );
            }

            // Sensors
            Command::CreateSensor {
                device_id,
                key,
                sensor_name,
                metric_id,
                metadata_tags,
                reply,
            } => {
                let _ = reply.send(
                    self.service
                        .create_sensor(device_id, key, sensor_name, metric_id, metadata_tags)
                        .await,
                );
            }
            Command::GetSensor { id, reply } => {
                let _ = reply.send(self.service.get_sensor(id).await);
            }
            Command::UpdateSensor {
                id,
                key,
                sensor_name,
                metric_id,
                metadata_tags,
                reply,
            } => {
                let _ = reply.send(
                    self.service
                        .update_sensor(id, key, sensor_name, metric_id, metadata_tags)
                        .await,
                );
            }
            Command::DeleteSensor { id, reply } => {
                let _ = reply.send(self.service.delete_sensor(id).await);
            }
            Command::ListSensors { reply } => {
                let _ = reply.send(self.service.list_sensors().await);
            }

            // MQTT hot path
            Command::AnnounceDevice {
                device_address,
                friendly_name,
                vendor,
                model_id,
            } => {
                self.service
                    .announce_device(device_address, friendly_name, vendor, model_id)
                    .await;
            }
            Command::UpdateSensorValue {
                device_name,
                sensor_key,
                value,
            } => {
                self.service
                    .update_sensor_value(&device_name, &sensor_key, value)
                    .await;
            }
            Command::GetSnapshot { reply } => {
                let _ = reply.send(self.service.snapshot().clone());
            }
        }
    }
}

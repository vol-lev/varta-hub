use tokio::sync::mpsc;
use tracing::info;
use varta_domain::{models::device::DeviceAddress, services::{
    ServiceContext, bootstrap_service, device_service, device_type_service, ingest_service,
    sensor_service,
}};

use super::messages::Command;

pub struct StateKeeper {
    pub(super) rx: mpsc::Receiver<Command>,
    pub(super) ctx: ServiceContext,
}

impl StateKeeper {
    pub async fn run(mut self) {
        bootstrap_service::load(&mut self.ctx).await;
        let state = self.ctx.state();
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
                let _ = reply.send(Ok(device_type_service::list(&self.ctx)));
            }
            Command::GetDeviceType { id, reply } => {
                let _ = reply.send(device_type_service::get(&self.ctx, id));
            }
            Command::RegisterDeviceType { device_type, reply } => {
                let _ = reply.send(device_type_service::register(&mut self.ctx, device_type).await);
            }
            Command::UpdateDeviceType { input, reply } => {
                let _ = reply.send(device_type_service::update(&mut self.ctx, input).await);
            }
            Command::DeleteDeviceType { id, reply } => {
                let _ = reply.send(device_type_service::delete(&mut self.ctx, id).await);
            }

            // Devices
            Command::ListDevices { reply } => {
                let _ = reply.send(device_service::list(&self.ctx).await);
            }
            Command::GetDevice { id, reply } => {
                let _ = reply.send(device_service::get(&self.ctx, id).await);
            }
            Command::RegisterDevice {
                device_type_id,
                device_name,
                metadata_tags,
                reply,
            } => {
                let _ = reply.send(
                    device_service::register(
                        &mut self.ctx,
                        device_type_id,
                        device_name,
                        metadata_tags,
                    )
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
                    device_service::update(
                        &mut self.ctx,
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
                let _ = reply.send(device_service::delete(&mut self.ctx, id).await);
            }
            Command::GetSensorsForDevice { device_id, reply } => {
                let _ = reply.send(sensor_service::get_for_device(&self.ctx, device_id).await);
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
                    device_service::create(
                        &mut self.ctx,
                        name,
                        device_type_id,
                        device_address.map(DeviceAddress::from),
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
                    sensor_service::create(
                        &mut self.ctx,
                        device_id,
                        key,
                        sensor_name,
                        metric_id,
                        metadata_tags,
                    )
                    .await,
                );
            }
            Command::GetSensor { id, reply } => {
                let _ = reply.send(sensor_service::get(&self.ctx, id).await);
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
                    sensor_service::update(
                        &mut self.ctx,
                        id,
                        key,
                        sensor_name,
                        metric_id,
                        metadata_tags,
                    )
                    .await,
                );
            }
            Command::DeleteSensor { id, reply } => {
                let _ = reply.send(sensor_service::delete(&mut self.ctx, id).await);
            }
            Command::ListSensors { reply } => {
                let _ = reply.send(sensor_service::list(&self.ctx).await);
            }

            // MQTT
            Command::AnnounceDevice {
                device_address,
                friendly_name,
                vendor,
                model_id,
            } => {
                ingest_service::announce_device(
                    &mut self.ctx,
                    device_address,
                    friendly_name,
                    vendor,
                    model_id,
                )
                .await;
            }
            Command::UpdateSensorValue {
                device_name,
                sensor_key,
                value,
            } => {
                ingest_service::update_sensor_value(
                    &mut self.ctx,
                    &device_name,
                    &sensor_key,
                    value,
                )
                .await;
            }
            Command::GetSnapshot { reply } => {
                let _ = reply.send(ingest_service::snapshot(&self.ctx).clone());
            }
            Command::RestoreInstant { instant, reply } => {
                self.ctx.set_instant(instant);
                let _ = reply.send(());
            }
        }
    }
}

use std::collections::HashMap;

use super::context::ServiceContext;
use super::hub_state::HubState;
use super::{
    bootstrap_service, device_service, device_type_service, ingest_service, sensor_service,
};
use crate::error::DomainResult;
use crate::models::device::{Device, DeviceAggregate, DeviceId};
use crate::models::device_type::{
    CreateDeviceType, DeviceType, DeviceTypeId, SensorKey, UpdateDeviceType,
};
use crate::models::metric::MetricId;
use crate::models::sensor::{Sensor, SensorId};
use crate::models::snapshot::SystemInstant;
use crate::models::value::SensorValue;
use crate::ports::device_repository::DeviceRepository;
use crate::ports::device_type_repository::DeviceTypeRepository;
use crate::ports::measurement_repository::MeasurementRepository;
use crate::ports::metadata_repository::MetadataRepository;
use crate::ports::sensor_repository::SensorRepository;

// Composition root for all domain services. Owns the ServiceContext and delegates
// to focused service modules. Keeps the same public API as the old HubService so
// varta-web state_keeper needs only a type-name swap.
pub struct HubDomain {
    ctx: ServiceContext,
}

impl HubDomain {
    pub fn new(
        device_type_repo: Box<dyn DeviceTypeRepository>,
        device_repo: Box<dyn DeviceRepository>,
        sensor_repo: Box<dyn SensorRepository>,
        metadata_repo: Box<dyn MetadataRepository>,
        measurement_repo: Box<dyn MeasurementRepository>,
    ) -> Self {
        Self {
            ctx: ServiceContext::new(
                device_type_repo,
                device_repo,
                sensor_repo,
                metadata_repo,
                measurement_repo,
            ),
        }
    }

    pub fn state(&self) -> &HubState {
        &self.ctx.state
    }

    // --- Startup ---

    pub async fn load_from_db(&mut self) {
        bootstrap_service::load(&mut self.ctx).await;
    }

    // --- Device types ---

    pub fn list_device_types(&self) -> Vec<DeviceType> {
        device_type_service::list(&self.ctx)
    }

    pub fn get_device_type(&self, id: DeviceTypeId) -> DomainResult<DeviceType> {
        device_type_service::get(&self.ctx, id)
    }

    pub async fn register_device_type(
        &mut self,
        input: CreateDeviceType,
    ) -> DomainResult<DeviceType> {
        device_type_service::register(&mut self.ctx, input).await
    }

    pub async fn update_device_type(
        &mut self,
        input: UpdateDeviceType,
    ) -> DomainResult<DeviceType> {
        device_type_service::update(&mut self.ctx, input).await
    }

    pub async fn delete_device_type(&mut self, id: DeviceTypeId) -> DomainResult<()> {
        device_type_service::delete(&mut self.ctx, id).await
    }

    // --- Devices ---

    pub async fn list_devices(&self) -> DomainResult<Vec<Device>> {
        device_service::list(&self.ctx).await
    }

    pub async fn get_device(&self, id: DeviceId) -> DomainResult<Device> {
        device_service::get(&self.ctx, id).await
    }

    pub async fn register_device(
        &mut self,
        device_type_id: DeviceTypeId,
        device_name: String,
        metadata_tags: HashMap<String, String>,
    ) -> DomainResult<DeviceAggregate> {
        device_service::register(&mut self.ctx, device_type_id, device_name, metadata_tags).await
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
        device_service::update(
            &mut self.ctx,
            id,
            name,
            device_type_id,
            device_address,
            is_active,
            metadata_tags,
        )
        .await
    }

    pub async fn delete_device(&mut self, id: DeviceId) -> DomainResult<()> {
        device_service::delete(&mut self.ctx, id).await
    }

    pub async fn create_device(
        &mut self,
        name: String,
        device_type_id: Option<DeviceTypeId>,
        device_address: Option<String>,
        is_active: bool,
        metadata_tags: HashMap<String, String>,
    ) -> DomainResult<Device> {
        device_service::create(
            &mut self.ctx,
            name,
            device_type_id,
            device_address,
            is_active,
            metadata_tags,
        )
        .await
    }

    // --- Sensors ---

    pub async fn get_sensors_for_device(&self, device_id: DeviceId) -> DomainResult<Vec<Sensor>> {
        sensor_service::get_for_device(&self.ctx, device_id).await
    }

    pub async fn create_sensor(
        &mut self,
        device_id: DeviceId,
        key: String,
        sensor_name: Option<String>,
        metric_id: MetricId,
        metadata_tags: Option<HashMap<String, String>>,
    ) -> DomainResult<Sensor> {
        sensor_service::create(
            &mut self.ctx,
            device_id,
            key,
            sensor_name,
            metric_id,
            metadata_tags,
        )
        .await
    }

    pub async fn get_sensor(&self, id: SensorId) -> DomainResult<Sensor> {
        sensor_service::get(&self.ctx, id).await
    }

    pub async fn update_sensor(
        &mut self,
        id: SensorId,
        key: String,
        sensor_name: Option<String>,
        metric_id: MetricId,
        metadata_tags: Option<HashMap<String, String>>,
    ) -> DomainResult<Sensor> {
        sensor_service::update(
            &mut self.ctx,
            id,
            key,
            sensor_name,
            metric_id,
            metadata_tags,
        )
        .await
    }

    pub async fn delete_sensor(&mut self, id: SensorId) -> DomainResult<()> {
        sensor_service::delete(&mut self.ctx, id).await
    }

    pub async fn list_sensors(&self) -> DomainResult<Vec<Sensor>> {
        sensor_service::list(&self.ctx).await
    }

    // --- MQTT hot path ---

    pub async fn announce_device(
        &mut self,
        device_address: String,
        friendly_name: String,
        vendor: Option<String>,
        model_id: Option<String>,
    ) {
        ingest_service::announce_device(
            &mut self.ctx,
            device_address,
            friendly_name,
            vendor,
            model_id,
        )
        .await;
    }

    pub async fn update_sensor_value(
        &mut self,
        device_name: &str,
        sensor_key: &SensorKey,
        value: SensorValue,
    ) {
        ingest_service::update_sensor_value(&mut self.ctx, device_name, sensor_key, value).await;
    }

    pub fn snapshot(&self) -> &SystemInstant {
        ingest_service::snapshot(&self.ctx)
    }
}

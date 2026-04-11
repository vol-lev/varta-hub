use super::hub_state::HubState;
use crate::models::snapshot::SystemInstant;
use crate::ports::device_repository::DeviceRepository;
use crate::ports::device_type_repository::DeviceTypeRepository;
use crate::ports::measurement_repository::MeasurementRepository;
use crate::ports::metadata_repository::MetadataRepository;
use crate::ports::sensor_repository::SensorRepository;

pub struct ServiceContainer {
    pub(crate) device_type_repo: Box<dyn DeviceTypeRepository>,
    pub(crate) device_repo: Box<dyn DeviceRepository>,
    pub(crate) sensor_repo: Box<dyn SensorRepository>,
    pub(crate) metadata_repo: Box<dyn MetadataRepository>,
    pub(crate) measurement_repo: Box<dyn MeasurementRepository>,
}

impl ServiceContainer {
    pub fn new(
        device_type_repo: Box<dyn DeviceTypeRepository>,
        device_repo: Box<dyn DeviceRepository>,
        sensor_repo: Box<dyn SensorRepository>,
        metadata_repo: Box<dyn MetadataRepository>,
        measurement_repo: Box<dyn MeasurementRepository>,
    ) -> Self {
        Self {
            device_type_repo,
            device_repo,
            sensor_repo,
            metadata_repo,
            measurement_repo,
        }
    }
}

pub struct ServiceContext {
    pub(crate) state: HubState,
    pub(crate) container: ServiceContainer,
}

impl ServiceContext {
    pub fn new(container: ServiceContainer) -> Self {
        Self {
            state: HubState::new(),
            container,
        }
    }

    pub fn state(&self) -> &HubState {
        &self.state
    }

    pub fn set_instant(&mut self, instant: SystemInstant) {
        self.state.set_instant(instant);
    }
}

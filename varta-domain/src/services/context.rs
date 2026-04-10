use super::hub_state::HubState;
use crate::ports::device_repository::DeviceRepository;
use crate::ports::device_type_repository::DeviceTypeRepository;
use crate::ports::measurement_repository::MeasurementRepository;
use crate::ports::metadata_repository::MetadataRepository;
use crate::ports::sensor_repository::SensorRepository;

// Shared context threaded through all service functions to avoid circular deps.
pub(super) struct ServiceContext {
    pub(super) state: HubState,
    pub(super) device_type_repo: Box<dyn DeviceTypeRepository>,
    pub(super) device_repo: Box<dyn DeviceRepository>,
    pub(super) sensor_repo: Box<dyn SensorRepository>,
    pub(super) metadata_repo: Box<dyn MetadataRepository>,
    pub(super) measurement_repo: Box<dyn MeasurementRepository>,
}

impl ServiceContext {
    pub(super) fn new(
        device_type_repo: Box<dyn DeviceTypeRepository>,
        device_repo: Box<dyn DeviceRepository>,
        sensor_repo: Box<dyn SensorRepository>,
        metadata_repo: Box<dyn MetadataRepository>,
        measurement_repo: Box<dyn MeasurementRepository>,
    ) -> Self {
        Self {
            state: HubState::new(),
            device_type_repo,
            device_repo,
            sensor_repo,
            metadata_repo,
            measurement_repo,
        }
    }
}

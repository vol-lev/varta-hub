use std::collections::HashMap;

use crate::models::device::{DeviceAggregate, DeviceId};
use crate::models::device_type::{DeviceType, DeviceTypeId, SensorKey};
use crate::models::sensor::SensorId;
use crate::models::snapshot::SystemInstant;

/// In-memory hub state. All fields are populated on startup and mutated via HubService methods.
pub struct HubState {
    pub(crate) device_types: HashMap<DeviceTypeId, DeviceType>,
    /// device_name → aggregate
    pub(crate) devices: HashMap<String, DeviceAggregate>,
    /// device_name → sensor_key → sensor_id  (fast-path index for MQTT hot path)
    pub(crate) sensor_lookup: HashMap<String, HashMap<SensorKey, SensorId>>,
    pub(crate) instant: SystemInstant,
    /// device_address → DeviceId  (quarantined/unidentified devices)
    pub(crate) quarantine: HashMap<String, DeviceId>,
}

impl HubState {
    pub fn new() -> Self {
        Self {
            instant: SystemInstant::now(),
            device_types: HashMap::new(),
            devices: HashMap::new(),
            sensor_lookup: HashMap::new(),            
            quarantine: HashMap::new(),
        }
    }

    pub fn device_types(&self) -> &HashMap<DeviceTypeId, DeviceType> {
        &self.device_types
    }

    pub fn devices(&self) -> &HashMap<String, DeviceAggregate> {
        &self.devices
    }

    pub fn sensor_lookup(&self) -> &HashMap<String, HashMap<SensorKey, SensorId>> {
        &self.sensor_lookup
    }

    pub fn instant(&self) -> &SystemInstant {
        &self.instant
    }

    pub fn quarantine(&self) -> &HashMap<String, DeviceId> {
        &self.quarantine
    }
}

impl Default for HubState {
    fn default() -> Self {
        Self::new()
    }
}

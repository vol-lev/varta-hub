use std::collections::HashMap;

use varta_domain::models::device::{DeviceAggregate, DeviceId};
use varta_domain::models::device_type::{DeviceType, DeviceTypeId, SensorKey};
use varta_domain::models::sensor::SensorId;
use varta_domain::models::snapshot::SystemInstant;

/// In-memory hub state. All fields are populated by the actor on startup and mutated via commands.
pub struct HubState {
    pub device_types: HashMap<DeviceTypeId, DeviceType>,
    /// device_name → aggregate
    pub devices: HashMap<String, DeviceAggregate>,
    /// device_name → sensor_key → sensor_id  (fast-path index for MQTT hot path)
    pub sensor_lookup: HashMap<String, HashMap<SensorKey, SensorId>>,
    pub instant: SystemInstant,
    /// device_address → DeviceId  (quarantined/unidentified devices)
    pub quarantine: HashMap<String, DeviceId>,
}

impl HubState {
    pub fn new() -> Self {
        Self {
            device_types: HashMap::new(),
            devices: HashMap::new(),
            sensor_lookup: HashMap::new(),
            instant: SystemInstant::empty(),
            quarantine: HashMap::new(),
        }
    }
}

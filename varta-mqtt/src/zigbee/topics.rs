// Centralized bridge topic constructors to avoid scattered string literals across binaries.

pub fn bridge_devices_topic(prefix: &str) -> String {
    format!("{prefix}/bridge/devices")
}

pub fn bridge_event_topic(prefix: &str) -> String {
    format!("{prefix}/bridge/event")
}

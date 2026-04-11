// Centralized bridge topic constructors to avoid scattered string literals across binaries.

pub fn bridge_devices_topic(prefix: &str) -> String {
    format!("{prefix}/bridge/devices")
}

pub fn bridge_event_topic(prefix: &str) -> String {
    format!("{prefix}/bridge/event")
}

// Wildcard for everything under the bridge namespace (bridge/devices, bridge/event, ...)
pub fn bridge_wildcard_topic(prefix: &str) -> String {
    format!("{prefix}/bridge/#")
}

// Single-level wildcard for direct device telemetry topics like {prefix}/{friendly_name}
pub fn all_devices_wildcard_topic(prefix: &str) -> String {
    format!("{prefix}/+")
}

/// Extracts the friendly_name from a topic like {prefix}/{friendly_name}.
pub fn topic_to_friendly_name(topic: &str, prefix: &str) -> Option<String> {
    let prefix_with_slash = format!("{prefix}/");
    let name = topic.strip_prefix(&prefix_with_slash)?;
    if name.is_empty() || name.contains('/') {
        return None;
    }
    Some(name.to_string())
}

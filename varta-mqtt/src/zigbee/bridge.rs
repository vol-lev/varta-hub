use varta_domain::models::device_type::SensorKey;
use varta_domain::models::value::SensorValue;

use crate::zigbee::topics;

/// Parse an MQTT message into a (device_name, Vec<(SensorKey, SensorValue)>) pair.
///
/// Returns `None` if the topic doesn't match the expected prefix format or the payload
/// isn't valid JSON.
pub fn parse_mqtt_message(
    topic: &str,
    payload: &str,
    topic_prefix: &str,
) -> Option<(String, Vec<(SensorKey, SensorValue)>)> {
    let prefix_with_slash = format!("{topic_prefix}/");
    let device_name = topic.strip_prefix(&prefix_with_slash)?.to_string();
    if device_name.is_empty() || device_name.contains('/') {
        return None;
    }

    let map: serde_json::Map<String, serde_json::Value> = serde_json::from_str(payload).ok()?;

    let readings = map
        .into_iter()
        .filter_map(|(k, v)| {
            let sensor_value = match v {
                serde_json::Value::Number(n) => Some(SensorValue::Metric(n.as_f64()?)),
                serde_json::Value::Bool(b) => Some(SensorValue::Indicator(b)),
                serde_json::Value::String(s) => Some(SensorValue::Status(s)),
                _ => None,
            }?;
            Some((SensorKey::new(k), sensor_value))
        })
        .collect();

    Some((device_name, readings))
}

/// A Z2M device_joined announcement from the bridge/event topic.
pub struct DeviceAnnouncement {
    pub device_address: String,
    pub friendly_name: String,
}

/// Parses `{prefix}/bridge/event` for device_joined events.
/// Returns None for any other topic or event type.
pub fn parse_bridge_event(
    topic: &str,
    payload: &str,
    topic_prefix: &str,
) -> Option<DeviceAnnouncement> {
    let expected_topic = topics::bridge_event_topic(topic_prefix);
    if topic != expected_topic {
        return None;
    }

    let v: serde_json::Value = serde_json::from_str(payload).ok()?;
    if v.get("type")?.as_str()? != "device_joined" {
        return None;
    }

    let data = v.get("data")?;
    let device_address = data.get("ieee_address")?.as_str()?.to_string();
    let friendly_name = data.get("friendly_name")?.as_str()?.to_string();

    Some(DeviceAnnouncement {
        device_address,
        friendly_name,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numeric_and_bool_payload() {
        let topic = "zigbee2mqtt/my_sensor";
        let payload = r#"{"temperature":21.5,"occupancy":true,"action":"single"}"#;
        let (name, readings) = parse_mqtt_message(topic, payload, "zigbee2mqtt").unwrap();
        assert_eq!(name, "my_sensor");
        assert_eq!(readings.len(), 3);
    }

    #[test]
    fn returns_none_for_wrong_prefix() {
        assert!(parse_mqtt_message("other/topic", r#"{}"#, "zigbee2mqtt").is_none());
    }

    #[test]
    fn returns_none_for_nested_topic() {
        assert!(parse_mqtt_message("zigbee2mqtt/a/b", r#"{}"#, "zigbee2mqtt").is_none());
    }

    #[test]
    fn parse_bridge_event_device_joined() {
        let payload = r#"{"type":"device_joined","data":{"ieee_address":"0xAABB","friendly_name":"test_device"}}"#;
        let ann = parse_bridge_event("zigbee2mqtt/bridge/event", payload, "zigbee2mqtt").unwrap();
        assert_eq!(ann.device_address, "0xAABB");
        assert_eq!(ann.friendly_name, "test_device");
    }

    #[test]
    fn parse_bridge_event_wrong_topic() {
        let payload =
            r#"{"type":"device_joined","data":{"ieee_address":"0xAABB","friendly_name":"x"}}"#;
        assert!(parse_bridge_event("zigbee2mqtt/other/topic", payload, "zigbee2mqtt").is_none());
    }

    #[test]
    fn parse_bridge_event_wrong_event_type() {
        let payload =
            r#"{"type":"device_leave","data":{"ieee_address":"0xAABB","friendly_name":"x"}}"#;
        assert!(parse_bridge_event("zigbee2mqtt/bridge/event", payload, "zigbee2mqtt").is_none());
    }

    #[test]
    fn parse_bridge_event_missing_fields() {
        let payload = r#"{"type":"device_joined","data":{}}"#;
        assert!(parse_bridge_event("zigbee2mqtt/bridge/event", payload, "zigbee2mqtt").is_none());
    }
}

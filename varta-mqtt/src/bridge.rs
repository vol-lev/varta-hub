use varta_domain::models::device_type::SensorKey;
use varta_domain::models::value::SensorValue;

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
}

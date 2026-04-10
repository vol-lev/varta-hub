use std::borrow::Cow;

use tokio_util::sync::CancellationToken;
use varta_mqtt::MqttClient;

use crate::app::state_keeper::StateHandle;

// TODO: switch to individual device subscriptions in case of performance issues
pub async fn start(
    client: &MqttClient,
    prefix: &str,
    state: StateHandle,
    cancel: CancellationToken,
) {
    let topic = Cow::Owned(varta_mqtt::zigbee::topics::all_devices_wildcard_topic(
        prefix,
    ));
    let (tx, mut rx) = tokio::sync::mpsc::channel::<varta_mqtt::MqttMessage>(256);
    client.subscribe(topic, tx).await;

    let prefix = prefix.to_string();
    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    tracing::info!("telemetry subscription shutting down");
                    break;
                }
                maybe_msg = rx.recv() => {
                    let Some(msg) = maybe_msg else { break };
                    let topic = msg.topic.as_ref();
                    let payload = msg.body.as_str();
                    tracing::debug!(%topic, %payload, "incoming device telemetry");

                    // Only accept messages published by known-active devices.
                    // Also drops bridge/* messages that leaked through the fan-out dispatch.
                    let Some(device_name) = active_device_from_topic(topic, &prefix, &state)
                    else {
                        continue;
                    };

                    if let Some((_, readings)) =
                        varta_mqtt::bridge::parse_mqtt_message(topic, payload, &prefix)
                    {
                        for (key, value) in readings {
                            state.update_sensor_value(device_name.clone(), key, value);
                        }
                    }
                }
            }
        }
    });
}

// Returns Some(device_name) only when topic is {prefix}/{friendly_name}
// and that friendly_name belongs to an active device.
fn active_device_from_topic(topic: &str, prefix: &str, state: &StateHandle) -> Option<String> {
    let prefix_with_slash = format!("{prefix}/");
    let name = topic.strip_prefix(&prefix_with_slash)?;
    if name.is_empty() || name.contains('/') {
        return None;
    }
    if !state.is_active_device(name) {
        return None;
    }
    Some(name.to_string())
}

use std::borrow::Cow;

use chrono::Utc;
use tokio_util::sync::CancellationToken;
use varta_domain::models::device::DeviceName;
use varta_mqtt::{MqttClient, zigbee};

use crate::app::pulse_buffer::PulseBuffer;
use crate::app::state_keeper::StateHandle;

// TODO: switch to individual device subscriptions in case of performance issues
pub async fn start(
    client: &MqttClient,
    prefix: &str,
    state: StateHandle,
    buffer: PulseBuffer,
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
                    let arrived = Utc::now();
                    let Some(msg) = maybe_msg else { break };
                    let topic = msg.topic.as_ref();
                    let payload = msg.body.as_str();
                    tracing::debug!(%topic, %payload, %arrived, "incoming device telemetry");

                    // Only accept messages published by known active devices.
                    // Also drops bridge/* messages that leaked through the fan-out dispatch.
                    let Some(device_name) = active_device_from_topic(topic, &prefix, &state)
                    else {
                        continue;
                    };

                    if let Some((_, readings)) =
                        zigbee::bridge::parse_mqtt_message(topic, payload, &prefix)
                    {
                        for (key, value) in readings {
                            buffer.stash(device_name.clone(), key, value, arrived);
                        }
                    }
                }
            }
        }
    });
}

/// Returns Some(device_name) only when topic is {prefix}/{friendly_name}
/// and that friendly_name belongs to an active device.
fn active_device_from_topic(topic: &str, prefix: &str, state: &StateHandle) -> Option<DeviceName> {
    let name = zigbee::topics::topic_to_friendly_name(topic, prefix)?;
    if !state.is_active_device(&name) {
        return None;
    }
    Some(DeviceName::from(name))
}

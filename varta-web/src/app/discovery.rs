use std::borrow::Cow;

use async_trait::async_trait;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tracing::info;
use varta_domain::error::DomainResult;
use varta_domain::models::device::{DeviceAddress, DeviceName};
use varta_domain::models::device_type::{ModelId, Vendor};
use varta_domain::ports::discovery::{DiscoveredDevice, DiscoveryService};
use varta_mqtt::{MqttClient, zigbee};

use crate::app::state_keeper::StateHandle;

pub struct MqttDiscoveryService {
    state: StateHandle,
}

impl MqttDiscoveryService {
    pub fn new(state: StateHandle) -> Self {
        Self { state }
    }
}

#[async_trait]
impl DiscoveryService for MqttDiscoveryService {
    async fn process_snapshot(&self, devices: Vec<DiscoveredDevice>) -> DomainResult<()> {
        info!(count = devices.len(), "processing discovery snapshot");
        for d in devices {
            self.state
                .announce_device(d.device_address, d.friendly_name, d.vendor, d.model_id);
        }
        Ok(())
    }
}

// Start the discovery loop: subscribes to {prefix}/bridge/# and dispatches
// bridge/devices snapshots and bridge/event join announcements.
pub async fn start(
    client: &MqttClient,
    prefix: &str,
    state: StateHandle,
    cancel: CancellationToken,
) {
    let topic = Cow::Owned(zigbee::topics::bridge_wildcard_topic(prefix));
    let (tx, mut rx) = mpsc::channel::<varta_mqtt::MqttMessage>(64);
    client.subscribe(topic, tx).await;

    let prefix = prefix.to_string();
    tokio::spawn(async move {
        let devices_topic = zigbee::topics::bridge_devices_topic(&prefix);
        let event_topic = zigbee::topics::bridge_event_topic(&prefix);
        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    tracing::info!("discovery subscription shutting down");
                    break;
                }
                maybe_msg = rx.recv() => {
                    let Some(msg) = maybe_msg else { break };
                    let topic = msg.topic.as_ref();
                    if topic == devices_topic {
                        match serde_json::from_str::<zigbee::ZigbeeDevices>(&msg.body) {
                            Ok(devices) => handle_bridge_devices(devices, &state),
                            Err(e) => tracing::warn!(%topic, "bridge/devices parse failed: {e}"),
                        }
                    } else if topic == event_topic {
                        if let Some(ann) =
                            zigbee::bridge::parse_bridge_event(topic, &msg.body, &prefix)
                        {
                            state.announce_device(
                                DeviceAddress::from(ann.device_address),
                                DeviceName::from(ann.friendly_name),
                                None,
                                None,
                            );
                        }
                    } else {
                        tracing::trace!(%topic, "ignored bridge message");
                    }
                }
            }
        }
    });
}

fn handle_bridge_devices(devices: varta_mqtt::zigbee::ZigbeeDevices, state: &StateHandle) {
    let total = devices.len();
    let valid: Vec<_> = devices
        .into_iter()
        .filter(|d| d.interview_completed && !d.disabled)
        .collect();
    tracing::info!(
        total,
        announcing = valid.len(),
        "received bridge/devices snapshot"
    );
    for d in valid {
        let vendor = d
            .definition
            .as_ref()
            .map(|def| Vendor::new(def.vendor.clone()));
        let model = d
            .definition
            .as_ref()
            .map(|def| ModelId::new(def.model.clone()));
        state.announce_device(
            DeviceAddress::new(d.ieee_address),
            DeviceName::new(d.friendly_name),
            vendor,
            model,
        );
    }
}

use async_trait::async_trait;
use tracing::info;
use varta_domain::error::DomainResult;
use varta_domain::ports::discovery::{DiscoveredDevice, DiscoveryService};
use varta_mqtt::MqttClient;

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

// Start the discovery loop: subscribes to bridge/devices and announces each
// interview-completed device via the state handle.
pub async fn start(
    client: &MqttClient,
    prefix: &str,
    state: StateHandle,
) -> tokio::task::JoinHandle<()> {
    varta_mqtt::zigbee::subscriber::subscribe_bridge_devices(client, prefix, move |devices| {
        let total = devices.len();
        let valid: Vec<_> = devices
            .into_iter()
            .filter(|d| d.interview_completed && !d.disabled)
            .collect();
        info!(
            total,
            announcing = valid.len(),
            "received bridge/devices snapshot"
        );
        for d in valid {
            // use definition.vendor/model (Z2M normalized) not raw manufacturer/model_id
            let vendor = d.definition.as_ref().map(|def| def.vendor.clone());
            let model = d.definition.as_ref().map(|def| def.model.clone());
            state.announce_device(d.ieee_address, d.friendly_name, vendor, model);
        }
    })
    .await
}

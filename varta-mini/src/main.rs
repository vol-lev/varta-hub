use std::borrow::Cow;

use tracing::{debug, info};
use varta_mqtt::config::MqttConfig;
use varta_mqtt::zigbee::ZigbeeDevices;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("varta_mini=debug")
        .init();

    let config = MqttConfig {
        host: "127.0.0.1".to_string(),
        port: 1883,
        client_id: "varta-hub-core-poc".to_string(),
        keep_alive_secs: 30,
    };

    tracing::info!(
        host = %config.host,
        port = config.port,
        client_id = %config.client_id,
        "connecting to MQTT broker"
    );

    let client = varta_mqtt::connect(&config);

    let handle = client
        .sub::<ZigbeeDevices, _>(Cow::Borrowed("zigbee2mqtt/bridge/devices"), |devices| {
            for d in &devices {
                info!(name = %d.friendly_name, addr = %d.ieee_address, "device");
                debug!("{d:?}");
            }
        })
        .await;

    handle.await.unwrap();
}

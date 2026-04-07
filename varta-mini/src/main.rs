use tracing::info;
use varta_mqtt::config::MqttConfig;
use varta_mqtt::subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("varta_mini=info")
        .init();

    let config = MqttConfig {
        host: "127.0.0.1".to_string(),
        port: 1883,
        client_id: "varta-hub-core-poc".to_string(),
        keep_alive_secs: 30,
    };

    subscriber::run(&config, "zigbee2mqtt/+", |topic, payload| {
        info!("[{topic}] -> {payload}");
    })
    .await;
}

use std::time::Duration;

use rumqttc::{AsyncClient, EventLoop, MqttOptions, QoS};

use crate::config::MqttConfig;

pub fn connect(config: &MqttConfig) -> (AsyncClient, EventLoop) {
    let mut opts = MqttOptions::new(&config.client_id, &config.host, config.port);
    opts.set_keep_alive(Duration::from_secs(config.keep_alive_secs));
    AsyncClient::new(opts, 10)
}

pub async fn publish(client: &AsyncClient, topic: &str, payload: &str) {
    if let Err(e) = client
        .publish(topic, QoS::AtLeastOnce, false, payload.as_bytes())
        .await
    {
        tracing::warn!("MQTT publish error on {topic}: {e}");
    }
}

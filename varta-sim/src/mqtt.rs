use rumqttc::{AsyncClient, EventLoop, MqttOptions, QoS};
use std::time::Duration;

pub fn connect(host: &str, port: u16, client_id: &str) -> (AsyncClient, EventLoop) {
    let mut opts = MqttOptions::new(client_id, host, port);
    opts.set_keep_alive(Duration::from_secs(5));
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

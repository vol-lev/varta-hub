use rumqttc::{AsyncClient, Event, MqttOptions, Packet, QoS};
use std::time::Duration;
use tracing::{error, info, warn};

use crate::config::MqttConfig;

pub fn connect(config: &MqttConfig) -> (AsyncClient, rumqttc::EventLoop) {
    let mut opts = MqttOptions::new(&config.client_id, &config.host, config.port);
    opts.set_keep_alive(Duration::from_secs(config.keep_alive_secs));
    opts.set_max_packet_size(65536, 65536);
    AsyncClient::new(opts, 10)
}

pub async fn run<F>(config: &MqttConfig, subscribe_topic: &str, on_publish: F)
where
    F: Fn(&str, &str) + Send + 'static,
{
    let (client, mut event_loop) = connect(config);
    let topic = subscribe_topic.to_string();

    loop {
        match event_loop.poll().await {
            Ok(Event::Incoming(Packet::ConnAck(_))) => {
                info!("Connected to broker");
                if let Err(e) = client.subscribe(&topic, QoS::AtMostOnce).await {
                    error!("Failed to subscribe: {e}");
                }
            }
            Ok(Event::Incoming(Packet::Publish(p))) => {
                match std::str::from_utf8(&p.payload) {
                    Ok(payload) => on_publish(&p.topic, payload),
                    Err(_) => warn!("[{}] -> <invalid UTF-8>", p.topic),
                }
            }
            Ok(_) => {}
            Err(e) => {
                error!("Connection error: {e}");
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
}

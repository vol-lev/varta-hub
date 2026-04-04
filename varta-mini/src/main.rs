use rumqttc::{AsyncClient, Event, MqttOptions, Packet, QoS};
use tracing::{error, info, warn};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("varta_mini=info")
        .init();

    let mut opts = MqttOptions::new("varta-hub-core-poc", "127.0.0.1", 1883);
    opts.set_keep_alive(std::time::Duration::from_secs(30));
    // Increase the limit. 
    // Parameters: (max_incoming_size, max_outgoing_size)
    // 64 * 1024 = 65536 bytes
    opts.set_max_packet_size(65536, 65536);    

    let (client, mut event_loop) = AsyncClient::new(opts, 10);

    loop {
        match event_loop.poll().await {
            Ok(Event::Incoming(Packet::ConnAck(_))) => {
                info!("Connected to broker");
                if let Err(e) = client.subscribe("zigbee2mqtt/+", QoS::AtMostOnce).await {
                    error!("Failed to subscribe: {e}");
                }
            }
            Ok(Event::Incoming(Packet::Publish(p))) => {
                match std::str::from_utf8(&p.payload) {
                    Ok(payload) => info!("[{}] -> {}", p.topic, payload),
                    Err(_) => warn!("[{}] -> <invalid UTF-8>", p.topic),
                }
            }
            Ok(_) => {}
            Err(e) => {
                error!("Connection error: {e}");
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            }
        }
    }
}

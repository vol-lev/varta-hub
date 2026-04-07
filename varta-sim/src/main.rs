mod config;
mod device;
mod device_type;

use std::time::Duration;

use clap::Parser;
use tracing::info;
use varta_mqtt::config::MqttConfig;
use varta_mqtt::publisher;

#[derive(Parser)]
#[command(
    name = "varta-sim",
    about = "Zigbee device simulator — publishes MQTT telemetry"
)]
struct Cli {
    #[arg(short, long, default_value = "config.yaml")]
    conf: String,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();
    let raw = std::fs::read_to_string(&cli.conf)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", cli.conf));
    let cfg: config::Config =
        serde_yaml::from_str(&raw).unwrap_or_else(|e| panic!("invalid config: {e}"));

    info!(
        host = %cfg.mqtt_host,
        port = cfg.mqtt_port,
        prefix = %cfg.mqtt_topic_prefix,
        devices = cfg.devices.len(),
        tick_ms = cfg.tick_ms,
        "varta-sim starting"
    );

    let mqtt_config = MqttConfig {
        host: cfg.mqtt_host.clone(),
        port: cfg.mqtt_port,
        client_id: "varta-sim".to_string(),
        keep_alive_secs: 5,
    };

    let (client, mut eventloop) = publisher::connect(&mqtt_config);

    tokio::spawn(async move {
        loop {
            if let Err(e) = eventloop.poll().await {
                tracing::error!("MQTT event loop error: {e}");
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        }
    });

    let global_n = cfg.publish_every_n_ticks;
    let mut devices: Vec<device::SimDevice> = cfg
        .devices
        .iter()
        .map(|d| {
            let dt = device::DeviceType::from_str(&d.device_type)
                .unwrap_or_else(|| panic!("unknown device_type: {}", d.device_type));
            device::SimDevice::new(
                d.name.clone(),
                dt,
                d.publish_every_n_ticks.unwrap_or(global_n),
                d.flip_probability.unwrap_or(0.01),
            )
        })
        .collect();

    let mut rng = rand::thread_rng();
    let mut interval = tokio::time::interval(Duration::from_millis(cfg.tick_ms));

    loop {
        interval.tick().await;
        for dev in &mut devices {
            if let Some(payload) = device::tick(dev, &mut rng) {
                let topic = format!("{}/{}", cfg.mqtt_topic_prefix, dev.name);
                publisher::publish(&client, &topic, &payload).await;
                info!(topic, bytes = payload.len(), "published");
            }
        }
    }
}

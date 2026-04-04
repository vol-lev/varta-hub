use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    #[serde(default = "default_mqtt_host")]
    pub mqtt_host: String,
    #[serde(default = "default_mqtt_port")]
    pub mqtt_port: u16,
    #[serde(default = "default_mqtt_topic_prefix")]
    pub mqtt_topic_prefix: String,
    #[serde(default = "default_tick_ms")]
    pub tick_ms: u64,
    #[serde(default = "default_publish_every_n_ticks")]
    pub publish_every_n_ticks: u32,
    pub devices: Vec<DeviceConfig>,
}

fn default_mqtt_host() -> String {
    "localhost".to_string()
}
fn default_mqtt_port() -> u16 {
    1883
}
fn default_mqtt_topic_prefix() -> String {
    "zigbee2mqtt".to_string()
}
fn default_tick_ms() -> u64 {
    50
}
fn default_publish_every_n_ticks() -> u32 {
    20
}

#[derive(Debug, Deserialize)]
pub struct DeviceConfig {
    pub name: String,
    pub device_type: String,
    pub publish_every_n_ticks: Option<u32>,
    pub flip_probability: Option<f64>,
}

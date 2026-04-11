use std::borrow::Cow;
use std::net::IpAddr;

use serde::Deserialize;

use crate::app::types::LogLevel;

fn default_app_name() -> Cow<'static, str> {
    Cow::Borrowed(env!("CARGO_PKG_NAME"))
}

fn default_log_dir() -> String {
    ".".to_string()
}

fn default_keep_alive_secs() -> u64 {
    30
}

fn default_snapshot_interval_secs() -> u64 {
    30
}

fn default_snapshot_max_age_secs() -> u64 {
    300
}

fn default_pulse_hz() -> f64 {
    0.1
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: IpAddr,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DbConfig {
    pub path: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MqttSettings {
    pub host: String,
    pub port: u16,
    pub topic_prefix: String,
    #[serde(default = "default_keep_alive_secs")]
    pub keep_alive_secs: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LogConfig {
    pub level: LogLevel,
    #[serde(default = "default_log_dir")]
    pub dir: String,
    #[serde(default = "default_app_name")]
    pub app_name: Cow<'static, str>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub db: DbConfig,
    pub mqtt: MqttSettings,
    pub log: LogConfig,
    #[serde(default = "default_snapshot_interval_secs")]
    pub snapshot_interval_secs: u64,
    #[serde(default = "default_snapshot_max_age_secs")]
    pub snapshot_max_age_secs: u64,
    #[serde(default = "default_pulse_hz")]
    pub pulse_hz: f64,
}

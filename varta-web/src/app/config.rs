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

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub server_host: IpAddr,
    pub server_port: u16,
    pub log_level: LogLevel,
    #[serde(default = "default_app_name")]
    pub app_name: Cow<'static, str>,
    #[serde(default = "default_log_dir")]
    pub log_dir: String,
    pub db_path: String,
    pub mqtt_host: String,
    pub mqtt_port: u16,
    pub mqtt_topic_prefix: String,
}

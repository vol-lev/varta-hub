use clap::Parser;
use serde::Serialize;

use crate::app::types::LogLevel;

#[derive(Debug, Parser)]
#[command(name = "varta-web", about = "varta-hub IoT service", version)]
pub struct Cli {
    #[arg(long, default_value = "config.toml")]
    pub conf: String,
    #[arg(long)]
    pub log_level: Option<LogLevel>,
    #[arg(long)]
    pub db_path: Option<String>,
    #[arg(long)]
    pub mqtt_host: Option<String>,
    #[arg(long)]
    pub mqtt_port: Option<u16>,
}

#[derive(Debug, Serialize)]
pub struct CliOverrides {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_level: Option<LogLevel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub db_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mqtt_host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mqtt_port: Option<u16>,
}

impl From<&Cli> for CliOverrides {
    fn from(cli: &Cli) -> Self {
        CliOverrides {
            log_level: cli.log_level,
            db_path: cli.db_path.clone(),
            mqtt_host: cli.mqtt_host.clone(),
            mqtt_port: cli.mqtt_port,
        }
    }
}

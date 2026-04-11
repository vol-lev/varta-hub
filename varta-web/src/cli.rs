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

#[derive(Debug, Serialize, Default)]
struct CliDbOverrides {
    #[serde(skip_serializing_if = "Option::is_none")]
    path: Option<String>,
}

#[derive(Debug, Serialize, Default)]
struct CliMqttOverrides {
    #[serde(skip_serializing_if = "Option::is_none")]
    host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    port: Option<u16>,
}

#[derive(Debug, Serialize, Default)]
struct CliLogOverrides {
    #[serde(skip_serializing_if = "Option::is_none")]
    level: Option<LogLevel>,
}

#[derive(Debug, Serialize, Default)]
pub struct CliOverrides {
    #[serde(skip_serializing_if = "Option::is_none")]
    db: Option<CliDbOverrides>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mqtt: Option<CliMqttOverrides>,
    #[serde(skip_serializing_if = "Option::is_none")]
    log: Option<CliLogOverrides>,
}

impl From<&Cli> for CliOverrides {
    fn from(cli: &Cli) -> Self {
        let db = cli.db_path.as_ref().map(|path| CliDbOverrides {
            path: Some(path.clone()),
        });

        let mqtt = if cli.mqtt_host.is_some() || cli.mqtt_port.is_some() {
            Some(CliMqttOverrides {
                host: cli.mqtt_host.clone(),
                port: cli.mqtt_port,
            })
        } else {
            None
        };

        let log = cli
            .log_level
            .map(|level| CliLogOverrides { level: Some(level) });

        CliOverrides { db, mqtt, log }
    }
}

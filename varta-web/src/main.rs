use std::net::SocketAddr;

use anyhow::Context;
use clap::Parser;
use tokio::signal;
use varta_db::repos::device_repo::SqliteDeviceRepo;
use varta_db::repos::device_type_repo::SqliteDeviceTypeRepo;
use varta_db::repos::metadata_repo::SqliteMetadataRepo;
use varta_db::repos::sensor_repo::SqliteSensorRepo;
use varta_web::app::state_keeper::StateHandle;
use varta_web::cli::Cli;
use varta_web::infra::api_handlers;
use varta_web::setup::config::build_config;
use varta_web::setup::logging::init_logging;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let config = build_config(&cli).context("failed to load configuration")?;
    let _guards = init_logging(&config);

    tracing::info!(
        app = %config.app_name,
        db_path = %config.db_path,
        mqtt_host = %config.mqtt_host,
        mqtt_port = config.mqtt_port,
        "starting varta-web"
    );

    let pool = varta_db::pool::build_pool(&config.db_path)
        .await
        .context("failed to create database pool")?;
    varta_db::migrations::run_migrations(&pool)
        .await
        .context("failed to run database migrations")?;

    // Build repos and state keeper
    let (state_handle, keeper) = StateHandle::new(
        1024,
        Box::new(SqliteDeviceTypeRepo::new(pool.clone())),
        Box::new(SqliteDeviceRepo::new(pool.clone())),
        Box::new(SqliteSensorRepo::new(pool.clone())),
        Box::new(SqliteMetadataRepo::new(pool.clone())),
    );

    // Spawn actor (loads from DB, then enters message loop)
    tokio::spawn(keeper.run());

    // Spawn MQTT subscriber
    let mqtt_config = varta_mqtt::config::MqttConfig {
        host: config.mqtt_host.clone(),
        port: config.mqtt_port,
        client_id: format!("{}-subscriber", config.app_name),
        keep_alive_secs: 30,
    };
    let subscribe_topic = format!("{}/#", config.mqtt_topic_prefix);
    let prefix = config.mqtt_topic_prefix.clone();
    let handle_clone = state_handle.clone();
    tokio::spawn(async move {
        varta_mqtt::subscriber::run(&mqtt_config, &subscribe_topic, move |topic, payload| {
            if let Some((device_name, readings)) =
                varta_mqtt::bridge::parse_mqtt_message(topic, payload, &prefix)
            {
                for (key, value) in readings {
                    handle_clone.update_sensor_value(device_name.clone(), key, value);
                }
            }
            if let Some(ann) = varta_mqtt::bridge::parse_bridge_event(topic, payload, &prefix) {
                handle_clone.announce_device(ann.device_address, ann.friendly_name);
            }
        })
        .await;
    });

    let addr = SocketAddr::new(config.server_host, config.server_port);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("listening on http://{addr}");
    tracing::info!("swagger UI at http://{addr}/swagger-ui/");

    api_handlers::serve(listener, shutdown_signal(), state_handle).await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}

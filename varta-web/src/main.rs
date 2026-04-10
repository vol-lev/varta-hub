use std::borrow::Cow;
use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::Context;
use clap::Parser;
use tokio::signal;
use varta_db::repos::device_repo::SqliteDeviceRepo;
use varta_db::repos::device_type_repo::SqliteDeviceTypeRepo;
use varta_db::repos::measurement_repo::SqliteMeasurementRepo;
use varta_db::repos::metadata_repo::SqliteMetadataRepo;
use varta_db::repos::metric_repo::SqliteMetricRepo;
use varta_db::repos::sensor_repo::SqliteSensorRepo;
use varta_db::repos::unit_repo::SqliteUnitRepo;
use varta_domain::ports::measurement_repository::MeasurementRepository;
use varta_domain::ports::metadata_repository::MetadataRepository;
use varta_domain::ports::metric_repository::MetricRepository;
use varta_domain::ports::unit_repository::UnitRepository;
use varta_web::app::discovery;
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
        Box::new(SqliteMeasurementRepo::new(pool.clone())),
    );

    // Spawn actor (loads from DB, then enters message loop)
    tokio::spawn(keeper.run());

    let metric_repo: Arc<dyn MetricRepository + Send + Sync> =
        Arc::new(SqliteMetricRepo::new(pool.clone()));
    let unit_repo: Arc<dyn UnitRepository + Send + Sync> =
        Arc::new(SqliteUnitRepo::new(pool.clone()));
    let metadata_repo: Arc<dyn MetadataRepository + Send + Sync> =
        Arc::new(SqliteMetadataRepo::new(pool.clone()));
    let measurement_repo: Arc<dyn MeasurementRepository> =
        Arc::new(SqliteMeasurementRepo::new(pool.clone()));

    // Spawn MQTT subscriber
    let mqtt_config = varta_mqtt::config::MqttConfig {
        host: config.mqtt_host.clone(),
        port: config.mqtt_port,
        client_id: format!("{}-subscriber", config.app_name),
        keep_alive_secs: config.mqtt_keep_alive_secs,
    };
    let subscribe_topic = Cow::Owned(format!("{}/#", config.mqtt_topic_prefix));
    let client = varta_mqtt::connect(&mqtt_config);
    let (tx, mut rx) = tokio::sync::mpsc::channel::<varta_mqtt::MqttMessage>(256);
    client.subscribe(subscribe_topic, tx).await;
    tokio::spawn({
        let prefix = config.mqtt_topic_prefix.clone();
        let state_handle = state_handle.clone();
        async move {
            while let Some(msg) = rx.recv().await {
                let topic = msg.topic.as_ref();
                let payload = msg.body.as_str();
                if let Some((device_name, readings)) =
                    varta_mqtt::bridge::parse_mqtt_message(topic, payload, &prefix)
                {
                    for (key, value) in readings {
                        state_handle.update_sensor_value(device_name.clone(), key, value);
                    }
                }
                if let Some(ann) = varta_mqtt::bridge::parse_bridge_event(topic, payload, &prefix) {
                    // Bridge events don't carry vendor/model, so identity is unknown here.
                    state_handle.announce_device(ann.device_address, ann.friendly_name, None, None);
                }
            }
        }
    });

    // Spawn discovery: subscribes to bridge/devices and auto-creates inactive devices
    discovery::start(&client, &config.mqtt_topic_prefix, state_handle.clone()).await;

    let addr = SocketAddr::new(config.server_host, config.server_port);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("listening on http://{addr}");
    tracing::info!("swagger UI at http://{addr}/swagger-ui/");

    api_handlers::serve(
        listener,
        shutdown_signal(),
        state_handle,
        metric_repo,
        unit_repo,
        metadata_repo,
        measurement_repo,
    )
    .await?;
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

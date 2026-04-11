use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use clap::Parser;
use tokio::signal;
use tokio_util::sync::CancellationToken;
use varta_db::repos::device_repo::SqliteDeviceRepo;
use varta_db::repos::device_type_repo::SqliteDeviceTypeRepo;
use varta_db::repos::measurement_repo::SqliteMeasurementRepo;
use varta_db::repos::metadata_repo::SqliteMetadataRepo;
use varta_db::repos::metric_repo::SqliteMetricRepo;
use varta_db::repos::sensor_repo::SqliteSensorRepo;
use varta_db::repos::snapshot_store::SqliteSnapshotStore;
use varta_db::repos::unit_repo::SqliteUnitRepo;
use varta_domain::ports::measurement_repository::MeasurementRepository;
use varta_domain::ports::metadata_repository::MetadataRepository;
use varta_domain::ports::metric_repository::MetricRepository;
use varta_domain::ports::unit_repository::UnitRepository;
use varta_web::app::pulse_buffer::PulseBuffer;
use varta_web::app::pulse_service::PulseService;
use varta_web::app::snapshot_service::SnapshotService;
use varta_web::app::state_keeper::StateHandle;
use varta_web::app::{discovery, telemetry};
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
        app = %config.log.app_name,
        db_path = %config.db.path,
        mqtt_host = %config.mqtt.host,
        mqtt_port = config.mqtt.port,
        "starting varta-web"
    );

    let pool = varta_db::pool::build_pool(&config.db.path)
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

    // Restore last snapshot on startup and periodically save it so it survives restarts.
    SnapshotService::new(
        Box::new(SqliteSnapshotStore::new(pool.clone())),
        state_handle.clone(),
        config.snapshot_interval_secs,
        config.snapshot_max_age_secs,
    )
    .spawn();

    let metric_repo: Arc<dyn MetricRepository + Send + Sync> =
        Arc::new(SqliteMetricRepo::new(pool.clone()));
    let unit_repo: Arc<dyn UnitRepository + Send + Sync> =
        Arc::new(SqliteUnitRepo::new(pool.clone()));
    let metadata_repo: Arc<dyn MetadataRepository + Send + Sync> =
        Arc::new(SqliteMetadataRepo::new(pool.clone()));
    let measurement_repo: Arc<dyn MeasurementRepository> =
        Arc::new(SqliteMeasurementRepo::new(pool.clone()));

    // Root cancellation token for background tasks (MQTT subscriptions).
    let shutdown = CancellationToken::new();

    let pulse_buffer = PulseBuffer::new();
    let pulse_hz = config.pulse_hz.clamp(1e-5, 100.0);
    let pulse_interval = Duration::from_secs_f64(1.0 / pulse_hz);
    tracing::info!(
        pulse_hz,
        interval_ms = pulse_interval.as_millis(),
        "pulse configured"
    );
    PulseService::new(
        pulse_buffer.clone(),
        state_handle.clone(),
        pulse_interval,
        shutdown.child_token(),
    )
    .spawn();

    // Seed the active-device set from the DB before any telemetry arrives.
    {
        let repo = SqliteDeviceRepo::new(pool.clone());
        state_handle
            .seed_active_devices(&repo)
            .await
            .context("failed to seed active-device set")?;
    }

    // Spawn MQTT subscriber
    let mqtt_config = varta_mqtt::config::MqttConfig {
        host: config.mqtt.host.clone(),
        port: config.mqtt.port,
        client_id: format!("{}-subscriber", config.log.app_name),
        keep_alive_secs: config.mqtt.keep_alive_secs,
    };
    let client = varta_mqtt::connect(&mqtt_config);

    // Bridge: {prefix}/bridge/# -> device snapshots + join/leave events
    discovery::start(
        &client,
        &config.mqtt.topic_prefix,
        state_handle.clone(),
        shutdown.child_token(),
    )
    .await;

    // Telemetry: {prefix}/+ -> direct device publishes like zigbee2mqtt/water-leak-bath
    telemetry::start(
        &client,
        &config.mqtt.topic_prefix,
        state_handle.clone(),
        pulse_buffer,
        shutdown.child_token(),
    )
    .await;

    let addr = SocketAddr::new(config.server.host, config.server.port);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("listening on http://{addr}");
    tracing::info!("swagger UI at http://{addr}/swagger-ui/");

    let shutdown_token = shutdown.clone();
    let shutdown_fut = async move {
        shutdown_signal().await;
        shutdown_token.cancel();
    };

    api_handlers::serve(
        listener,
        shutdown_fut,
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

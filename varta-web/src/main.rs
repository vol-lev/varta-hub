use std::net::SocketAddr;

use anyhow::Context;
use clap::Parser;
use tokio::signal;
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

    let addr = SocketAddr::new(config.server_host, config.server_port);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("listening on http://{addr}");
    tracing::info!("swagger UI at http://{addr}/swagger-ui/");

    api_handlers::serve(listener, shutdown_signal()).await?;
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

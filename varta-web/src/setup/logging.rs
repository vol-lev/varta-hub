use tracing::Level;
use tracing::dispatcher::set_global_default;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::{non_blocking, rolling};
use tracing_bunyan_formatter::{BunyanFormattingLayer, JsonStorageLayer};
use tracing_subscriber::Registry;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::fmt::writer::MakeWriterExt;
use tracing_subscriber::fmt;
use tracing_subscriber::layer::SubscriberExt;

use crate::app::config::AppConfig;

pub fn init_logging(config: &AppConfig) -> Vec<WorkerGuard> {
    tracing_log::LogTracer::init().expect("failed to set LogTracer");

    let level: Level = config.log_level.into();
    let level_filter = LevelFilter::from(config.log_level);

    let (nb_stdout, stdout_guard) = non_blocking(std::io::stdout());
    let (nb_stderr, stderr_guard) = non_blocking(std::io::stderr());

    let console_writer = nb_stderr.with_max_level(Level::WARN).or_else(nb_stdout);

    let console_layer = fmt::layer()
        .with_writer(console_writer)
        .with_span_events(FmtSpan::CLOSE)
        .with_thread_ids(true);

    let filename = format!("app-{}.log", chrono::Local::now().format("%Y%m%d_%H%M%S"));
    let file_appender = rolling::never(&config.log_dir, filename);
    let (nb_file, file_guard) = non_blocking(file_appender);

    let json_storage_layer = JsonStorageLayer;
    let bunyan_layer = BunyanFormattingLayer::new(config.app_name.to_string(), nb_file);

    let subscriber = Registry::default()
        .with(level_filter)
        .with(console_layer)
        .with(json_storage_layer)
        .with(bunyan_layer);

    set_global_default(subscriber.into()).expect("failed to set global subscriber");

    tracing::debug!("logging initialized at level {level}");

    vec![stdout_guard, stderr_guard, file_guard]
}

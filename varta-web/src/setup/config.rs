use config::{Config, Environment, File, FileFormat};

use crate::app::config::AppConfig;
use crate::app::error::AppError;
use crate::cli::{Cli, CliOverrides};

pub fn build_config(cli: &Cli) -> Result<AppConfig, AppError> {
    let overrides = CliOverrides::from(cli);
    let cli_json = serde_json::to_string(&overrides)
        .map_err(|e| AppError::Internal(anyhow::anyhow!("cli serialization: {e}")))?;

    let config = Config::builder()
        .add_source(File::new(&cli.conf, FileFormat::Toml).required(false))
        .add_source(
            Environment::with_prefix("CONF")
                .prefix_separator("_")
                .separator("__")
                .try_parsing(true),
        )
        .add_source(File::from_str(&cli_json, FileFormat::Json))
        .build()
        .map_err(AppError::Config)?
        .try_deserialize::<AppConfig>()
        .map_err(AppError::Config)?;

    Ok(config)
}

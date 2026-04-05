use sqlx::sqlite::SqlitePool;
use varta_domain::ports::device_repository::DeviceRepository;

pub struct SqliteDeviceRepo {
    pub pool: SqlitePool,
}

impl DeviceRepository for SqliteDeviceRepo {}

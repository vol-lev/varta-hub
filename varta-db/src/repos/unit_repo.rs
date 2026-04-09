use async_trait::async_trait;
use sqlx::SqlitePool;
use varta_domain::error::{DomainError, DomainResult};
use varta_domain::models::metric::UnitKey;
use varta_domain::models::unit::{Unit, UnitId};
use varta_domain::ports::unit_repository::UnitRepository;

use crate::error::map_db_err;

pub struct SqliteUnitRepo {
    pool: SqlitePool,
}

impl SqliteUnitRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

struct UnitRow {
    id: i64,
    unit: String,
    name: Option<String>,
    symbol: Option<String>,
    description: Option<String>,
}

impl UnitRow {
    fn into_domain(self) -> Unit {
        Unit::new(
            UnitId::new(self.id),
            UnitKey::new(self.unit),
            self.name,
            self.symbol,
            self.description,
        )
    }
}

#[async_trait]
impl UnitRepository for SqliteUnitRepo {
    async fn get_all(&self) -> DomainResult<Vec<Unit>> {
        let rows = sqlx::query_as!(
            UnitRow,
            r#"SELECT id as "id!", unit, name, symbol, description FROM cfg_units ORDER BY unit"#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| map_db_err("Unit", e))?;
        Ok(rows.into_iter().map(UnitRow::into_domain).collect())
    }

    async fn get_by_id(&self, id: &UnitId) -> DomainResult<Unit> {
        let id_val = id.into_inner();
        sqlx::query_as!(
            UnitRow,
            r#"SELECT id as "id!", unit, name, symbol, description FROM cfg_units WHERE id = $id"#,
            id_val
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_db_err("Unit", e))?
        .ok_or_else(|| DomainError::NotFound {
            entity: "Unit",
            id: id_val.to_string(),
        })
        .map(UnitRow::into_domain)
    }
}

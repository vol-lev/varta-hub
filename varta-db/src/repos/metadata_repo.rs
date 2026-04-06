use std::collections::{BTreeMap, HashMap};

use async_trait::async_trait;
use sqlx::{Row, SqlitePool};

use varta_domain::{
    error::{DomainError, DomainResult},
    models::metadata::{MetaValueId, Metadata},
    ports::metadata_repository::MetadataRepository,
};

use crate::error::map_db_err;

pub struct SqliteMetadataRepo {
    pool: SqlitePool,
}

impl SqliteMetadataRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

fn canonical_json(tags: &HashMap<String, String>) -> DomainResult<String> {
    let sorted: BTreeMap<&String, &String> = tags.iter().collect();
    serde_json::to_string(&sorted).map_err(|e| DomainError::Internal(Box::new(e)))
}

fn parse_tags(json: &str) -> DomainResult<HashMap<String, String>> {
    serde_json::from_str(json).map_err(|e| DomainError::Internal(Box::new(e)))
}

#[async_trait]
impl MetadataRepository for SqliteMetadataRepo {
    async fn get_by_id(&self, id: MetaValueId) -> DomainResult<Metadata> {
        let row = sqlx::query("SELECT id, data FROM cfg_meta_values WHERE id = ?")
            .bind(id.into_inner())
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| map_db_err("Metadata", e))?
            .ok_or_else(|| DomainError::NotFound {
                entity: "Metadata",
                id: id.into_inner().to_string(),
            })?;

        let data: String = row.get("data");
        let tags = parse_tags(&data)?;
        Ok(Metadata { id, tags })
    }

    async fn upsert(&self, tags: &HashMap<String, String>) -> DomainResult<Metadata> {
        let json = canonical_json(tags)?;
        // Canonical JSON bytes serve as content-addressed hash.
        let hash = json.as_bytes().to_vec();

        sqlx::query("INSERT OR IGNORE INTO cfg_meta_values (hash, data) VALUES (?, ?)")
            .bind(&hash)
            .bind(&json)
            .execute(&self.pool)
            .await
            .map_err(|e| map_db_err("Metadata", e))?;

        let row = sqlx::query("SELECT id FROM cfg_meta_values WHERE hash = ?")
            .bind(&hash)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| map_db_err("Metadata", e))?;

        let id: i64 = row.get("id");
        Ok(Metadata {
            id: MetaValueId::new(id),
            tags: tags.clone(),
        })
    }
}

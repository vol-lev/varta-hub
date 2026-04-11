use std::collections::{BTreeMap, HashMap};

use async_trait::async_trait;
use sqlx::SqlitePool;
use varta_domain::error::{DomainError, DomainResult};
use varta_domain::models::metadata::{MetaValueId, Metadata};
use varta_domain::ports::metadata_repository::MetadataRepository;

use crate::db_rows::MetadataRow;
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
        let id_val = id.into_inner();
        let row = sqlx::query_as!(
            MetadataRow,
            r#"SELECT id AS "id!", data AS "data!" FROM cfg_meta_values WHERE id = $id"#,
            id_val
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_db_err("Metadata", e))?
        .ok_or_else(|| DomainError::NotFound {
            entity: "Metadata",
            id: id_val.to_string(),
        })?;

        let tags = parse_tags(&row.data)?;
        Ok(Metadata::new(id, tags))
    }

    async fn upsert(&self, tags: &HashMap<String, String>) -> DomainResult<Metadata> {
        let json = canonical_json(tags)?;
        let hash = json.as_bytes().to_vec();

        sqlx::query!(
            "INSERT OR IGNORE INTO cfg_meta_values (hash, data) VALUES ($hash, $json)",
            hash,
            json
        )
        .execute(&self.pool)
        .await
        .map_err(|e| map_db_err("Metadata", e))?;

        let row = sqlx::query_as!(
            MetadataRow,
            r#"SELECT id AS "id!", data AS "data!" FROM cfg_meta_values WHERE hash = $hash"#,
            hash
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| map_db_err("Metadata", e))?;

        Ok(Metadata::new(MetaValueId::new(row.id), tags.clone()))
    }
}

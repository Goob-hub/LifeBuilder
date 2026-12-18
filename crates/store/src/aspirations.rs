use reflect_core::error::{EntityType, storage_err};
use sqlx::{SqlitePool, query, query_as};
use reflect_core::aspirations::{Aspiration, AspirationRepo};
use reflect_core::error::CoreError::{self};

use crate::convert::timestamp_to_sql;

#[derive(sqlx::FromRow)]
struct AspirationRow {
    id: String,
    title: String,
    description: Option<String>,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
    archived_at: Option<String>,
}

pub struct SqliteAspirationRepo {
    pool: SqlitePool
}

impl SqliteAspirationRepo {
    pub fn new(pool: SqlitePool) -> Self { 
        Self { 
            pool 
        } 
    }
}

impl TryFrom<AspirationRow> for Aspiration {
    type Error = CoreError;

    fn try_from(row: AspirationRow) -> Result<Self, Self::Error> {
        let aspiration = Aspiration {
            id: row.id.parse().map_err(storage_err)?,
            title: row.title,
            description: row.description,
            created_at: row.created_at.parse().map_err(storage_err)?,
            updated_at: row.updated_at.parse().map_err(storage_err)?,
            deleted_at: row.deleted_at.map(|string| string.parse()).transpose().map_err(storage_err)?,
            archived_at: row.archived_at.map(|string| string.parse()).transpose().map_err(storage_err)?,
        };
        
        Ok(aspiration)
    }
} 

impl AspirationRepo for SqliteAspirationRepo {

    async fn insert(&self, aspiration: &Aspiration) -> Result<(), CoreError> {
        query("INSERT INTO aspirations (id, title, description, created_at, updated_at, deleted_at, archived_at) VALUES ($1, $2, $3, $4, $5, $6, $7)")
            .bind(aspiration.id.to_string())
            .bind(aspiration.title.to_string())
            .bind(aspiration.description.as_deref().map(|s| s))
            .bind(timestamp_to_sql(aspiration.created_at))
            .bind(timestamp_to_sql(aspiration.updated_at))
            .bind(aspiration.deleted_at.map(timestamp_to_sql))
            .bind(aspiration.archived_at.map(timestamp_to_sql))
            .execute(&self.pool)
            .await
            .map_err(storage_err)?;

        Ok(())
    }

    async fn update(&self, aspiration: &Aspiration) -> Result<(), CoreError> {
        let res = query("UPDATE aspirations SET title = $1, description = $2, updated_at = $3, deleted_at = $4, archived_at = $5 WHERE id = $6")
            .bind(aspiration.title.to_string())
            .bind(aspiration.description.as_deref().map(|s| s))
            .bind(timestamp_to_sql(aspiration.updated_at))
            .bind(aspiration.deleted_at.map(timestamp_to_sql))
            .bind(aspiration.archived_at.map(timestamp_to_sql))
            .bind(aspiration.id.to_string())
            .execute(&self.pool)
            .await
            .map_err(storage_err)?;

        if res.rows_affected() == 0 {
            return Err(CoreError::NotFound { entity: EntityType::Aspiration, id: aspiration.id });
        }

        Ok(())
    }

    async fn get(&self, id: uuid::Uuid) -> Result<Option<Aspiration>, CoreError> {
        let res = query_as::<_, AspirationRow>("SELECT * FROM aspirations WHERE id = ? AND deleted_at IS NULL")
            .bind(id.to_string())
            .fetch_optional(&self.pool) 
            .await
            .map_err(storage_err)?;

        res.map(Aspiration::try_from).transpose()
    }

    //TODO: Decide on how to handle limiting number of returned values from list
    async fn list(&self, include_archived: bool) -> Result<Vec<Aspiration>, CoreError> {
        let sql_query = if include_archived == true {
            "SELECT * FROM aspirations WHERE deleted_at IS NULL ORDER BY created_at DESC, id DESC, -archived_at DESC"
        } else {
            "SELECT * FROM aspirations WHERE deleted_at IS NULL AND archived_at IS NULL ORDER BY created_at DESC, id DESC"
        };

        let res = query_as::<_, AspirationRow>(sql_query)
            .fetch_all(&self.pool)
            .await
            .map_err(storage_err)?;

        res.into_iter().map(|row| Aspiration::try_from(row)).collect()
    }

}
use std::error::Error;
use sqlx::SqlitePool;
use reflect_core::aspirations::{Aspiration, AspirationRepo};
use reflect_core::error::CoreError::{self};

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

struct PoolClone {
    pool: SqlitePool
}

/// Helper function to structure storage errors
fn storage_err<Err: Error + Send + Sync + 'static>(err: Err) -> CoreError {
    CoreError::Storage(Box::new(err))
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

// TODO: Implement
impl AspirationRepo for Aspiration{
    async fn insert(aspiration: &Aspiration) -> Result<Aspiration, CoreError> {
        
    }

    async fn get(id: uuid::Uuid) -> Result<Option<Aspiration>, CoreError> {
        
    }

    async fn list() -> Result<Vec<Aspiration>, CoreError> {
        
    }

    async fn save(aspiration: &Aspiration) -> impl Future<Output = Result<Aspiration, CoreError>> + Send {
        
    }
}
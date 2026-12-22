use reflect_core::{error::{CoreError, EntityType, storage_err}, habits::{Habit, HabitRepo}};
use sqlx::{SqlitePool, query, query_as};
use uuid::Uuid;

use crate::convert::{timestamp_from_sql, timestamp_to_sql};

#[derive(sqlx::FromRow)]
struct HabitRow {
    id: String,
    title: String,
    description: Option<String>,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
    archived_at: Option<String>
}

pub struct SqliteHabitRepo {
    pool: SqlitePool
}

impl SqliteHabitRepo {
    pub fn new(pool: SqlitePool) -> Self {
        Self {
            pool
        }
    }
}

impl TryFrom<HabitRow> for Habit {
    type Error = CoreError;

    fn try_from(row: HabitRow) -> Result<Self, Self::Error> {
        let habit = Habit {
            id: row.id.parse().map_err(storage_err)?,
            title: row.title,
            description: row.description,
            created_at: timestamp_from_sql(&row.created_at)?,
            updated_at: timestamp_from_sql(&row.updated_at)?,
            deleted_at: row.deleted_at.map(|string| timestamp_from_sql(&string)).transpose()?,
            archived_at: row.archived_at.map(|string| timestamp_from_sql(&string)).transpose()?
        };

        Ok(habit)
    }
}

impl HabitRepo for SqliteHabitRepo {
    async fn get(&self, id: Uuid) -> Result<Option<Habit>, CoreError> {
        let res = query_as::<_, HabitRow>("SELECT * FROM habits WHERE id = $1 AND deleted_at IS NULL")
        .bind(id.to_string())
        .fetch_optional(&self.pool).await
        .map_err(storage_err)?;

        let res = res.map(|h| Habit::try_from(h)).transpose();

        res
    }

    async fn insert(&self, habit: &Habit) -> Result<(), CoreError> {
        query("INSERT INTO habits (id, title, description, created_at, updated_at, deleted_at, archived_at) VALUES ($1, $2, $3, $4, $5, $6, $7)")
        .bind(habit.id.to_string())
        .bind(habit.title.to_string())
        .bind(habit.description.as_deref().map(|s| s))
        .bind(timestamp_to_sql(habit.created_at))
        .bind(timestamp_to_sql(habit.updated_at))
        .bind(habit.deleted_at.map(timestamp_to_sql))
        .bind(habit.archived_at.map(timestamp_to_sql))
        .execute(&self.pool)
        .await.map_err(storage_err)?;

        Ok(())
    }

    async fn update(&self, habit: &Habit) -> Result<(), CoreError> {
        let res = query("UPDATE habits SET title = $1, description = $2, updated_at = $3, deleted_at = $4, archived_at = $5 WHERE id = $6")
            .bind(habit.title.to_string())
            .bind(habit.description.as_deref().map(|s| s))
            .bind(timestamp_to_sql(habit.updated_at))
            .bind(habit.deleted_at.map(timestamp_to_sql))
            .bind(habit.archived_at.map(timestamp_to_sql))
            .bind(habit.id.to_string())
            .execute(&self.pool)
            .await
            .map_err(storage_err)?;

        if res.rows_affected() == 0 {
            return Err(CoreError::NotFound { entity: EntityType::Aspiration, id: habit.id });
        }

        Ok(())
    }

    async fn list(&self, include_archived: bool) -> Result<Vec<Habit>, CoreError> {
        let sql_query = if include_archived == true {
            "SELECT * FROM habits WHERE deleted_at IS NULL ORDER BY created_at DESC, id DESC, -archived_at DESC"
        } else {
            "SELECT * FROM habits WHERE deleted_at IS NULL AND archived_at IS NULL ORDER BY created_at DESC, id DESC"
        };

        let res = query_as::<_, HabitRow>(sql_query)
            .fetch_all(&self.pool)
            .await
            .map_err(storage_err)?;

        res.into_iter().map(|row| Habit::try_from(row)).collect()
    }
}
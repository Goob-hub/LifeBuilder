use jiff::{Timestamp};
use serde::Serialize;
use uuid::Uuid;

use crate::{error::CoreError, validation::{validate_description, validate_title}};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Habit {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub archived_at: Option<Timestamp>
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateHabit {
    pub title: String,
    pub description: Option<String>
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateHabit {
    pub title: Option<String>,
    pub description: Option<String>
}

pub trait HabitRepo {
    fn list(&self, include_archived: bool) -> impl Future<Output = Result<Vec<Habit>, CoreError>> + Send;
    fn get(&self, id: Uuid) -> impl Future<Output = Result<Option<Habit>, CoreError>> + Send;
    fn insert(&self, habit: &Habit) -> impl Future<Output = Result<(), CoreError>> + Send;
    fn update(&self, habit: &Habit) -> impl Future<Output = Result<(), CoreError>> + Send;
}

impl Habit {
    pub fn create(&self, habit_data: CreateHabit, id: Uuid,  now: Timestamp) -> Result<Self, CoreError> {
        let validated_title = validate_title(habit_data.title)?;
        let validated_desc = habit_data.description.map(validate_description).transpose()?.flatten();
        
        let habit = Habit {
            id: id,
            title: validated_title,
            description: validated_desc,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            archived_at: None
        };

        Ok(habit)
    }

    pub fn update(&mut self, habit_data: UpdateHabit, now: Timestamp) -> Result<(), CoreError> {
        
        if let Some(title) = habit_data.title {
            let validated_title = validate_title(title)?;
            self.title = validated_title;
        }

        if let Some(desc) = habit_data.description {
            let validated_desc = validate_description(desc)?;
            self.description = validated_desc
        }

        self.updated_at = now;

        Ok(())
    }

    pub fn archive(&mut self, now: Timestamp) -> Result<(), CoreError> {
        self.archived_at = Some(now);
        Ok(())
    }

    pub fn un_archive(&mut self) -> Result<(), CoreError> {
        self.archived_at = None;
        Ok(())
    }
    
    pub fn delete(&mut self, now: Timestamp) -> Result<(), CoreError> {
        self.deleted_at = Some(now);
        Ok(())
    }
} 
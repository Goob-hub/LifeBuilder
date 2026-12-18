use jiff::Timestamp;
use reflect_core::aspirations::{Aspiration, AspirationRepo, CreateAspiration, UpdateAspiration};
use reflect_store::aspirations::SqliteAspirationRepo;
use tauri::{State};
use uuid::Uuid;

use crate::{error::CommandError};

#[tauri::command]
pub async fn create_aspiration(repo: State<'_, SqliteAspirationRepo>, input: CreateAspiration) -> Result<Aspiration, CommandError> {
    let new_aspiration = Aspiration::create(input, Uuid::now_v7(), Timestamp::now())?;

    repo.insert(&new_aspiration).await?;

    Ok(new_aspiration)
}

#[tauri::command]
pub async fn list_aspirations(repo: State<'_, SqliteAspirationRepo>, include_archived: bool) -> Result<Vec<Aspiration>, CommandError> {
    let list = repo.list(include_archived).await?;

    Ok(list)
}

#[tauri::command]
pub async fn get_aspiration(repo: State<'_, SqliteAspirationRepo>, id: Uuid) -> Result<Aspiration, CommandError> {
    let aspiration = repo.get(id).await?;

    if let Some(aspiration) = aspiration {
        Ok(aspiration)
    } else {
        Err(CommandError::NotFound { message: format!("Could not find aspiration with id {id}") })
    }
}

#[tauri::command]
pub async fn update_aspiration(repo: State<'_, SqliteAspirationRepo>, id: Uuid, input: UpdateAspiration) -> Result<Aspiration, CommandError> {
    let aspiration = repo.get(id).await?;

    if let Some(mut aspiration) = aspiration {
        Aspiration::update(&mut aspiration, input, Timestamp::now())?;
    
        repo.update(&aspiration).await?;
        
        Ok(aspiration)
    } else {
        Err(CommandError::NotFound { message: format!("Could not find aspiration with id {id}") })
    }
}

#[tauri::command]
pub async fn archive_aspiration(repo: State<'_, SqliteAspirationRepo>, id: Uuid) -> Result<Aspiration, CommandError> {
    let aspiration = repo.get(id).await?;

    if let Some(mut aspiration) = aspiration {
        Aspiration::archive(&mut aspiration, Timestamp::now())?;
    
        repo.update(&aspiration).await?;
        
        Ok(aspiration)
    } else {
        Err(CommandError::NotFound { message: format!("Could not find aspiration with id {id}") })
    }
}

#[tauri::command]
pub async fn unarchive_aspiration(repo: State<'_, SqliteAspirationRepo>, id: Uuid) -> Result<Aspiration, CommandError> {
    let aspiration = repo.get(id).await?;

    if let Some(mut aspiration) = aspiration {
        Aspiration::un_archive(&mut aspiration)?;
    
        repo.update(&aspiration).await?;
        
        Ok(aspiration)
    } else {
        Err(CommandError::NotFound { message: format!("Could not find aspiration with id {id}") })
    }
}

#[tauri::command]
pub async fn delete_aspiration(repo: State<'_, SqliteAspirationRepo>, id: Uuid) -> Result<Aspiration, CommandError> {
    let aspiration = repo.get(id).await?;

    if let Some(mut aspiration) = aspiration {
        Aspiration::delete(&mut aspiration, Timestamp::now())?;
    
        repo.update(&aspiration).await?;
    
        Ok(aspiration)
    } else {
        Err(CommandError::NotFound { message: format!("Could not find aspiration with id {id}") })
    }
}

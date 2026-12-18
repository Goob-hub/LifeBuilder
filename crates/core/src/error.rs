use serde::Serialize;
use strum_macros::Display;
use thiserror::Error;
use uuid::Uuid;
use std::error::Error;

#[derive(Debug, Serialize, Display)]
pub enum EntityType {
    #[strum(serialize = "Aspiration")]
    Aspiration
}

#[derive(Debug, Serialize, Display)]
pub enum ValidationRule {
    #[strum(serialize = "Too long")]
    TooLong,
    #[strum(serialize = "Is empty")]
    Empty,
}

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Could not validate resource.")]
    Validation {field: String, rule: ValidationRule},

    #[error("Error with creating resource in database.")]
    Storage(#[source] Box<dyn Error + Send + Sync>), 
    
    #[error("Could not find resource.")]   
    NotFound {entity: EntityType, id: Uuid},
}

/// Helper function to structure storage errors
pub fn storage_err<Err: Error + Send + Sync + 'static>(err: Err) -> CoreError {
    CoreError::Storage(Box::new(err))
}

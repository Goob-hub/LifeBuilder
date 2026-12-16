use thiserror::Error;
use uuid::Uuid;
use std::error::Error;

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Could not validate resource.")]
    Validation {field: String, rule: String},

    #[error("Error with creating resource in database.")]
    Storage(#[source] Box<dyn Error + Send + Sync>), 
    
    #[error("Could not find resource.")]   
    NotFound {entity: String, id: Uuid},
}

/// Helper function to structure storage errors
pub fn storage_err<Err: Error + Send + Sync + 'static>(err: Err) -> CoreError {
    CoreError::Storage(Box::new(err))
}

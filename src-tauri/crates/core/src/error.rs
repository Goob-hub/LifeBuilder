use thiserror::Error;

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Could not validate resource.")]
    Validation(String),

    #[error("Error with creating resource in database.")]
    Storage(Box<dyn std::error::Error + Send + Sync>), 
    
    #[error("Could not find resource.")]   
    NotFound,
}
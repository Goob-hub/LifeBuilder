use reflect_core::error::CoreError;
use serde::Serialize;

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CommandError {
    Validation {field: String, rule: String, message: String},
    NotFound {message: String},
    Storage {message: String},
}

impl From<CoreError> for CommandError {
    fn from(value: CoreError) -> Self {
        match value {
            CoreError::Validation { field, rule } => {
                CommandError::Validation { 
                    field: field.clone(), 
                    rule: rule.clone(), 
                    message: format!("Could not validate {field} on rule {rule}") 
                }
            },

            CoreError::NotFound { entity, id } => {
                CommandError::NotFound { message: format!("{entity} with id {id} was not found.") }
            },

            CoreError::Storage(err) => {
                eprint!("Database error: {}", err);
                CommandError::Storage { message: format!("There was an issue with the database.")}   
            }
        }
    }
}
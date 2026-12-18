use reflect_core::error::{CoreError, ValidationRule};
use serde::Serialize;

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CommandError {
    Validation {field: String, rule: ValidationRule, message: String},
    NotFound {message: String},
    Storage {message: String},
}

impl From<CoreError> for CommandError {
    fn from(value: CoreError) -> Self {
        match value {
            CoreError::Validation { field, rule } => {
                let rule_string = rule.to_string();

                CommandError::Validation { 
                    field: field.clone(), 
                    rule, 
                    message: format!("Could not validate {} on rule {}", field, rule_string) 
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
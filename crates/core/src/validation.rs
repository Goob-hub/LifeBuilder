use crate::error::{CoreError, ValidationRule};

pub const TITLE_MAX: usize = 120;
pub const DESCRIPTION_MAX: usize = 2000;

/// Validates title length. Rejects inputs that are empty or too long
pub fn validate_title(title: String) -> Result<String, CoreError> {
    let trimmed_title = String::from(title.trim());

    if trimmed_title.chars().count() > TITLE_MAX {
        return Err(CoreError::Validation { 
            field: "title".to_string(), rule: ValidationRule::TooLong
        });
    } else if trimmed_title.chars().count() == 0 {
        return Err(CoreError::Validation { 
            field: "title".to_string(), rule: ValidationRule::TooLong
        });
    }

    Ok(trimmed_title)
}

/// Validates description length. Rejects inputs that are too long but accepts empty descriptions.
pub fn validate_description(desc: String) -> Result<Option<String>, CoreError> {
    let trimmed_desc = String::from(desc.trim());

    if trimmed_desc.chars().count() > DESCRIPTION_MAX {
        return Err(CoreError::Validation { 
            field: "description".to_string(), rule: ValidationRule::TooLong
        });
    } else if trimmed_desc.chars().count() == 0 {
        return Ok(None)
    }

    Ok(Some(trimmed_desc))
}
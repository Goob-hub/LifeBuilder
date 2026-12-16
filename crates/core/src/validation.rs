use crate::error::CoreError;

const TITLE_MAX: usize = 120;
const DESCRIPTION_MAX: usize = 2000;

/// Validates title length. Rejects inputs that are empty or too long
pub fn validate_title(title: String) -> Result<String, CoreError> {
    let trimmed_title = String::from(title.trim());

    if trimmed_title.chars().count() > TITLE_MAX {
        return Err(CoreError::Validation { 
            field: String::from("Title"), rule: String::from("Title is too long. Must not be over 120 characters in length.") 
        });
    } else if trimmed_title.chars().count() == 0 {
        return Err(CoreError::Validation { 
            field: String::from("Title"), rule: String::from("Title is empty.") 
        });
    }

    Ok(trimmed_title)
}

/// Validates description length. Rejects inputs that are too long but accepts empty descriptions.
pub fn validate_description(desc: String) -> Result<Option<String>, CoreError> {
    let trimmed_desc = String::from(desc.trim());

    if trimmed_desc.chars().count() > DESCRIPTION_MAX {
        return Err(CoreError::Validation { 
            field: String::from("Description"), rule: String::from("Description is too long. Must not be over 2000 characters in length.") 
        });
    } else if trimmed_desc.chars().count() == 0 {
        return Ok(None)
    }

    Ok(Some(trimmed_desc))
}
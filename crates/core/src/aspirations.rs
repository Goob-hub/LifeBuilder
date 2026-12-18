use jiff::{Timestamp};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{error::CoreError, validation::{validate_description, validate_title}};

/// What the frontend will send to create a aspiration. Will be sent in JSON.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAspiration {
    title: String,
    description: Option<String>,
}

/// What the frontend will send to update an aspiration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAspiration {
    title: Option<String>,
    description: Option<Option<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)] 
#[serde(rename_all = "camelCase")]
pub struct Aspiration {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
    pub archived_at: Option<Timestamp>
}

pub trait AspirationRepo {
    fn list(&self, include_archived: bool) -> impl Future<Output = Result<Vec<Aspiration>, CoreError>> + Send;
    fn get(&self, id: Uuid) -> impl Future<Output = Result<Option<Aspiration>, CoreError>> + Send;
    fn insert(&self, aspiration: &Aspiration) -> impl Future<Output = Result<(), CoreError>> + Send;
    fn update(&self, aspiration: &Aspiration) -> impl Future<Output = Result<(), CoreError>> + Send;
}

impl Aspiration {
    pub fn create(aspiration_data: CreateAspiration, id: Uuid, now: Timestamp) -> Result<Self, CoreError> {
        let validated_title = validate_title(aspiration_data.title)?;
        let validated_desc = aspiration_data.description.map(validate_description).transpose()?.flatten();

        let aspiration = Aspiration {
            id: id,
            title: validated_title,
            description: validated_desc,
            created_at: now,
            updated_at: now,
            deleted_at: None,
            archived_at: None
        };

        Ok(aspiration)
    }

    pub fn update(&mut self, aspiration_data: UpdateAspiration, now: Timestamp) -> Result<(), CoreError>{
        if let Some(title) = aspiration_data.title { 
            let new_title = validate_title(title)?;
            self.title = new_title;
        } 

        if let Some(desc) = aspiration_data.description {
            self.description = match desc {
                Some(text) => validate_description(text)?,
                None => None,
            };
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

#[cfg(test)] 
mod tests {
    
    use jiff::{Timestamp};
    use uuid::{Uuid};
    
    use crate::{aspirations::{Aspiration, CreateAspiration}, error::CoreError, validation::{DESCRIPTION_MAX, TITLE_MAX}};

    fn create_with_title(title: &str) -> Result<Aspiration, CoreError> {
        let aspiration = CreateAspiration {
            title: title.to_string(),
            description: Some("hello".to_string())
        };

        Aspiration::create(aspiration, Uuid::now_v7(), Timestamp::now())
    }

    fn create_with_desc(desc: Option<&str>) -> Result<Aspiration, CoreError> {

        let aspiration = CreateAspiration {
            title: "hello".to_string(),
            description: desc.map(|d| d.to_string())
        };
        
        Aspiration::create(aspiration, Uuid::now_v7(), Timestamp::now())
    }

    #[test]
    fn create_test() {
        let aspiration = create_with_title("hi");

        assert!(aspiration.is_ok());
    }
    
    #[test]
    fn empty_title_test() {
        let empty_title = create_with_title("");
        
        assert!(empty_title.is_err());
    }
    
    #[test]
    fn white_space_title_test() {
        let white_space = create_with_title("    ");

        assert!(white_space.is_err());
    }
    
    #[test]
    fn title_length_test() {
        let too_long = create_with_title(&"h".repeat(TITLE_MAX + 1));
        
        assert!(too_long.is_err());
    }
    
    #[test]
    fn multibyte_char_test() {
        let multibyte_chars = create_with_title(&"é".repeat(TITLE_MAX));

        assert!(multibyte_chars.is_ok());
    }

    #[test]
    fn description_length_test() {
        let too_long = create_with_desc(Some(&"h".repeat(DESCRIPTION_MAX + 1)));

        assert!(too_long.is_err());
    }

    #[test]
    fn empty_description_test() {
        let empty_description = create_with_desc(None);
        
        assert!(empty_description.is_ok());
    }
}
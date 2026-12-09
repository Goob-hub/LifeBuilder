use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::CoreError;

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
enum GoalStatus {
    Active,
    Achieved,
    Missed,
    Abandoned
}

/// What the frontend will send to create a goal. Will be sent in JSON
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateGoal {
    title: String,
    description: String,
    target_date: Timestamp
}

struct UpdateGoal {
    title: String,
    description: String,
    status: GoalStatus
}

#[derive(Debug, Clone, Serialize, Deserialize)] 
#[serde(rename_all = "camelCase")]
struct Goal {
    id: Uuid,
    created_at: Timestamp,
    updated_at: Timestamp,
    deleted_at: Option<Timestamp>,
    title: String,
    description: String,
    status: GoalStatus,
    closed_at: Option<Timestamp>
}

trait GoalRepo {
    fn create(&self, input: CreateGoal) -> impl Future<Output = Result<Goal, CoreError>> + Send;
    fn get(&self, id: Uuid) -> impl Future<Output = Result<Option<Goal>, CoreError>> + Send;
    fn list(&self) -> impl Future<Output = Result<Vec<Goal>, CoreError>> + Send;
    fn update(&self, id: Uuid, changes: UpdateGoal) -> impl Future<Output = Result<Goal, CoreError>> + Send;
    fn soft_delete(&self, id: Uuid) -> impl Future<Output = Result<(), CoreError>> + Send;
}

impl Goal {
    fn create(goal_data: CreateGoal, timestamp: Timestamp) -> Result<(), CoreError> {
        // Create a goal from our CreateGoal struct that the frontend sends us
        let trimmed_title = goal_data.title.trim().to_string();

        match trimmed_title.is_empty() {
            false => {
                Err(CoreError::NotFound)
            },
            true => {
                Ok(())
            }
        }
    }
}

#[cfg(test)] 
mod tests {

    use jiff::{Timestamp};

    use crate::{goals::{CreateGoal, Goal}};

    fn create_goal_test() {
        let goal_data = CreateGoal {
            title: String::from(""),
            description: String::from("hello"),
            target_date: Timestamp::now()
        };

        let goal = Goal::create(goal_data, Timestamp::now());

        assert!(goal.is_err())
    }
}
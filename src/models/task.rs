use laravel::model::model;
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct Task {
    pub id: i64,
    pub workspace_id: i64,
    pub title: String,
    pub due_on: Date,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

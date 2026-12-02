use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ContactExport {
    pub id: i64,
    pub workspace_id: i64,
    pub contents: String,
    pub generated_at: Timestamp,
}

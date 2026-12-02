use laravel::model::model;
use laravel::time::Timestamp;

use crate::crm::DealStage;

#[model]
pub struct Deal {
    pub id: i64,
    pub workspace_id: i64,
    pub name: String,
    pub amount_cents: i64,
    pub stage: DealStage,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

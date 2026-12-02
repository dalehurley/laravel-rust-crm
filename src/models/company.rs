use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Company {
    pub id: i64,
    pub workspace_id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Company {
    pub async fn in_workspace(id: i64, workspace: i64) -> laravel::Result<Self> {
        Self::query()
            .filter(Self::id.eq(id) & Self::workspace_id.eq(workspace))
            .first_or_fail()
            .await
    }

    pub async fn list(workspace: i64) -> laravel::Result<Vec<Self>> {
        Self::query()
            .filter(Self::workspace_id.eq(workspace))
            .order_by(Self::name.asc())
            .order_by(Self::id.asc())
            .get()
            .await
    }
}

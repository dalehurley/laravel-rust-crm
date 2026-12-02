use app::models::{User, Workspace};
use laravel::model::create;

pub async fn member(name: &str, can_edit: bool) -> laravel::Result<User> {
    let workspace = create!(Workspace { name }).await?;
    create!(User::factory() { workspace_id: Some(workspace.id), can_edit }).await
}

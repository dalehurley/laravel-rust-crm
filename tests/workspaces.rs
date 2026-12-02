use app::models::{User, Workspace};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_user_can_belong_to_a_workspace(app: Application) -> laravel::Result<()> {
    let workspace = create!(Workspace { name: "North" }).await?;
    let user = create!(User::factory() { workspace_id: Some(workspace.id) }).await?;
    app.assert_database_has(
        "users",
        json!({ "id": user.id, "workspace_id": workspace.id, "can_edit": false }),
    )
    .await;
    Ok(())
}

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

#[laravel::test]
async fn a_guest_is_redirected_and_a_member_sees_their_workspace(app: Application) -> laravel::Result<()> {
    let workspace = create!(Workspace { name: "North" }).await?;
    let member = create!(User::factory() { workspace_id: Some(workspace.id) }).await?;
    app.get("/crm").await.assert_redirect_to("/login");
    app.get("/crm")
        .acting_as(&member)
        .await
        .assert_inertia()
        .component("Crm/Dashboard")
        .equals("workspace", "North");
    assert!(member.editor_workspace().is_err());
    Ok(())
}

#[laravel::test]
async fn a_member_can_sign_in_with_a_password(app: Application) -> laravel::Result<()> {
    let workspace = create!(Workspace { name: "North" }).await?;
    let editor = create!(User::factory() {
        workspace_id: Some(workspace.id),
        can_edit: true,
    })
    .await?;
    app.post("/login")
        .form([("email", editor.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/crm");
    Ok(())
}

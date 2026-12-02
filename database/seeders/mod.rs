use laravel::db::seeder;
use laravel::model::create;

use crate::models::{User, Workspace};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if !laravel::config().app.env.is_local() {
        return Ok(());
    }

    let workspace = match Workspace::query()
        .filter(Workspace::name.eq("Harbour Demo"))
        .first()
        .await?
    {
        Some(workspace) => workspace,
        None => create!(Workspace { name: "Harbour Demo" }).await?,
    };

    for (name, email, can_edit) in [
        ("Demo Editor", "editor@example.test", true),
        ("Demo Viewer", "viewer@example.test", false),
    ] {
        if User::query().filter(User::email.eq(email)).first().await?.is_none() {
            create!(User {
                name,
                email,
                password: "harbour-local-demo",
                workspace_id: Some(workspace.id),
                can_edit,
            })
            .await?;
        }
    }

    Ok(())
}

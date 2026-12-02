use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};

use crate::models::{User, Workspace};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let workspace = Workspace::find_or_fail(user.require_workspace()?).await?;
    Ok(inertia::render(
        "Crm/Dashboard",
        props! {
            workspace => workspace.name,
            can_edit => user.can_edit,
        },
    ))
}

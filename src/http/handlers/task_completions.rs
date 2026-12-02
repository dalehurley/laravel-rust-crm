use laravel::auth::Authenticated;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Task, User};

pub async fn store(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let workspace = user.editor_workspace()?;
    let tasks = Task::query().filter(Task::workspace_id.eq(workspace) & Task::id.eq(id));
    tasks.first_or_fail().await?;
    update!(tasks.filter(Task::completed_at.is_null()) {
        completed_at: Some(laravel::now()),
    })
    .await?;
    Ok(Redirect::to("/crm/tasks"))
}

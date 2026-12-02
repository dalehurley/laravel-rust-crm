use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::models::{Task, User};

#[laravel::input]
#[validate(authenticated)]
pub struct TaskInput {
    #[validate(required, max_length(120))]
    title: String,
    due_on: Date,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let tasks = Task::query()
        .filter(Task::workspace_id.eq(user.require_workspace()?))
        .order_by(Task::due_on.asc())
        .order_by(Task::id.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Crm/Tasks",
        props! { tasks, can_edit => user.can_edit },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<TaskInput>,
) -> laravel::Result<Redirect> {
    let workspace_id = user.editor_workspace()?;
    create!(Task {
        workspace_id,
        title: input.title.trim(),
        due_on: input.due_on
    })
    .await?;
    Ok(Redirect::to("/crm/tasks"))
}

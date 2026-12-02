use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Company, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CompanyInput {
    #[validate(required, max_length(120))]
    name: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let companies = Company::list(user.require_workspace()?).await?;
    Ok(inertia::render(
        "Crm/Companies",
        props! { companies, can_edit => user.can_edit },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CompanyInput>,
) -> laravel::Result<Redirect> {
    let workspace_id = user.editor_workspace()?;
    create!(Company {
        workspace_id,
        name: input.name.trim()
    })
    .await?;
    Ok(Redirect::to("/crm/companies"))
}

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::crm::ContactName;
use crate::models::{Contact, User};

#[laravel::input]
#[validate(authenticated)]
pub struct ContactInput {
    #[validate(required, max_length(120))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let contacts = Contact::query()
        .filter(Contact::workspace_id.eq(user.require_workspace()?))
        .order_by(Contact::name.asc())
        .order_by(Contact::id.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Crm/Contacts",
        props! { contacts, can_edit => user.can_edit },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ContactInput>,
) -> laravel::Result<Redirect> {
    let workspace_id = user.editor_workspace()?;
    let mut name = ContactName::new(input.name);
    name.trim_in_place();

    create!(Contact {
        workspace_id,
        name: name.into_string(),
        email: input.email,
    })
    .await?;

    Ok(Redirect::to("/crm/contacts"))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<ContactInput>,
) -> laravel::Result<Redirect> {
    let mut contact = Contact::in_workspace(id, user.editor_workspace()?).await?;
    update!(contact {
        name: input.name.trim(),
        email: input.email
    })
    .await?;
    Ok(Redirect::to("/crm/contacts"))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    Contact::in_workspace(id, user.editor_workspace()?)
        .await?
        .delete()
        .await?;
    Ok(Redirect::to("/crm/contacts"))
}

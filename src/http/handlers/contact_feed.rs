use laravel::auth::Authenticated;
use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::models::{Contact, ContactSummary, User};

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Paginator<ContactSummary>>> {
    let page = Contact::query()
        .filter(Contact::workspace_id.eq(user.require_workspace()?))
        .order_by(Contact::name.asc())
        .order_by(Contact::id.asc())
        .paginate(20)
        .await?
        .map(ContactSummary::from);

    Ok(Json(page))
}

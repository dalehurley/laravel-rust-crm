use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::prelude::*;

use crate::jobs::ExportContacts;
use crate::models::{ContactExport, User};

pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    ExportContacts {
        workspace_id: user.editor_workspace()?,
    }
    .dispatch()
    .await?;
    Ok(Redirect::to("/crm/contacts"))
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let export = ContactExport::query()
        .filter(ContactExport::workspace_id.eq(user.require_workspace()?))
        .first_or_fail()
        .await?;
    Ok(
        Response::new(Download::new("contacts.json", export.contents))
            .with_header("cache-control", "private, no-store"),
    )
}

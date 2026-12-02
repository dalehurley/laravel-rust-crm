use laravel::model::row;
use laravel::queue::{Queueable, job};

use crate::models::{Contact, ContactExport, ContactSummary};

#[derive(Queueable)]
pub struct ExportContacts {
    pub workspace_id: i64,
}

#[job(tries = 3)]
impl ExportContacts {
    pub async fn handle(self) -> laravel::Result<()> {
        let contacts = Contact::query()
            .filter(Contact::workspace_id.eq(self.workspace_id))
            .order_by(Contact::id.asc())
            .limit(501)
            .get()
            .await?;

        if contacts.len() > 500 {
            return Err(laravel::Error::msg("Course export supports at most 500 contacts"));
        }

        let rows: Vec<_> = contacts.into_iter().map(ContactSummary::from).collect();
        let contents = serde_json::to_string_pretty(&rows).map_err(|error| laravel::Error::msg(error.to_string()))?;

        ContactExport::upsert(
            [row!(ContactExport {
                workspace_id: self.workspace_id,
                contents,
                generated_at: laravel::now(),
            })],
            [ContactExport::workspace_id],
            (ContactExport::contents, ContactExport::generated_at),
        )
        .await?;

        Ok(())
    }
}

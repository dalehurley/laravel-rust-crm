use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Contact {
    pub id: i64,
    pub workspace_id: i64,
    pub company_id: Option<i64>,
    pub name: String,
    pub email: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Contact {
    pub async fn in_workspace(id: i64, workspace: i64) -> laravel::Result<Self> {
        Self::query()
            .filter(Self::id.eq(id) & Self::workspace_id.eq(workspace))
            .first_or_fail()
            .await
    }
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct ContactSummary {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub company_id: Option<i64>,
}

impl From<Contact> for ContactSummary {
    fn from(contact: Contact) -> Self {
        Self {
            id: contact.id,
            name: contact.name,
            email: contact.email,
            company_id: contact.company_id,
        }
    }
}

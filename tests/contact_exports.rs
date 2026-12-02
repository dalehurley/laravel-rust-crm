mod support;

use app::jobs::ExportContacts;
use app::models::{Contact, ContactExport};
use laravel::testing::prelude::*;
use laravel::{model::create, queue};
use support::member;

#[laravel::test]
async fn only_editors_can_queue_a_workspace_export(app: Application) -> laravel::Result<()> {
    let editor = member("North", true).await?;
    let viewer = member("South", false).await?;
    let workspace_id = editor.require_workspace()?;
    let queue = queue::fake();
    app.post("/crm/contact-export")
        .acting_as(&viewer)
        .await
        .assert_forbidden();
    app.post("/crm/contact-export")
        .acting_as(&editor)
        .await
        .assert_redirect_to("/crm/contacts");
    queue.assert_pushed_where::<ExportContacts>(|job| job.workspace_id == workspace_id);
    Ok(())
}

#[laravel::test]
async fn a_repeated_export_stores_one_snapshot_and_downloads_are_scoped(app: Application) -> laravel::Result<()> {
    let editor = member("North", true).await?;
    let other = member("South", true).await?;
    let workspace_id = editor.require_workspace()?;

    for (workspace_id, name) in [(workspace_id, "Ada"), (other.require_workspace()?, "Other")] {
        create!(Contact {
            workspace_id,
            name,
            email: "contact@example.test"
        })
        .await?;
    }
    for _ in 0..2 {
        ExportContacts { workspace_id }.handle().await?;
    }
    app.assert_database_count("contact_exports", 1).await;
    let export = ContactExport::query().first_or_fail().await?;
    let contents: serde_json::Value = serde_json::from_str(&export.contents).unwrap();
    assert_eq!(contents.as_array().unwrap().len(), 1);
    assert_eq!(contents[0]["name"], "Ada");
    app.get("/crm/contact-export")
        .acting_as(&other)
        .await
        .assert_not_found();
    app.get("/crm/contact-export")
        .acting_as(&editor)
        .await
        .assert_ok()
        .assert_download("contacts.json");
    Ok(())
}

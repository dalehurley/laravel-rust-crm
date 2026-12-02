mod support;

use app::models::Contact;
use laravel::model::create;
use laravel::testing::prelude::*;
use support::member;

#[laravel::test]
async fn the_contact_feed_is_paginated_and_scoped_to_the_session_workspace(app: Application) -> laravel::Result<()> {
    let viewer = member("North", false).await?;
    let outsider = member("South", true).await?;

    for (workspace_id, name) in [
        (viewer.require_workspace()?, "Zoe"),
        (viewer.require_workspace()?, "Ada"),
        (outsider.require_workspace()?, "Other"),
    ] {
        create!(Contact {
            workspace_id,
            name,
            email: "contact@example.test"
        })
        .await?;
    }

    app.get("/crm/contacts.json")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();

    app.get("/crm/contacts.json?page=1")
        .acting_as(&viewer)
        .header("Accept", "application/json")
        .await
        .assert_ok()
        .assert_json_count_at("data", 2)
        .assert_json_path("data.0.name", "Ada")
        .assert_json_path("data.1.name", "Zoe")
        .assert_json_missing_path("data.0.workspace_id");

    Ok(())
}

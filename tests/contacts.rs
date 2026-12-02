mod support;

use app::models::Contact;
use laravel::model::create;
use laravel::testing::prelude::*;
use support::member;

#[laravel::test]
async fn an_editor_can_create_update_and_delete_a_contact(app: Application) -> laravel::Result<()> {
    let user = member("North", true).await?;
    let workspace_id = user.require_workspace()?;
    app.post("/crm/contacts")
        .acting_as(&user)
        .form([("name", "Ada Nguyen"), ("email", "ADA@example.test")])
        .await
        .assert_redirect_to("/crm/contacts");
    let contact = Contact::query()
        .filter(Contact::workspace_id.eq(workspace_id))
        .first_or_fail()
        .await?;
    assert_eq!(contact.email, "ada@example.test");

    let url = format!("/crm/contacts/{}", contact.id);
    app.patch(&url)
        .acting_as(&user)
        .form([("name", "Ada Shaw"), ("email", "ada@example.test")])
        .await
        .assert_redirect_to("/crm/contacts");
    assert_eq!(Contact::find_or_fail(contact.id).await?.name, "Ada Shaw");

    app.delete(&url)
        .acting_as(&user)
        .await
        .assert_redirect_to("/crm/contacts");
    app.assert_database_missing("contacts", json!({ "id": contact.id }))
        .await;
    Ok(())
}

#[laravel::test]
async fn contact_writes_validate_email_and_enforce_workspace_access(app: Application) -> laravel::Result<()> {
    let editor = member("North", true).await?;
    let viewer = member("South", false).await?;
    let other = create!(Contact {
        workspace_id: viewer.require_workspace()?,
        name: "Other team",
        email: "other@example.test",
    })
    .await?;

    app.post("/crm/contacts")
        .acting_as(&viewer)
        .json(json!({ "name": "Ada", "email": "ada@example.test" }))
        .await
        .assert_forbidden();
    app.post("/crm/contacts")
        .acting_as(&editor)
        .json(json!({ "name": "Ada", "email": "invalid" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);
    app.delete(format!("/crm/contacts/{}", other.id))
        .acting_as(&editor)
        .await
        .assert_not_found();
    app.assert_database_has("contacts", json!({ "id": other.id })).await;
    Ok(())
}

#[laravel::test]
async fn the_contact_company_must_belong_to_the_same_workspace(app: Application) -> laravel::Result<()> {
    use app::models::Company;

    let editor = member("North", true).await?;
    let outsider = member("South", true).await?;
    let workspace_id = editor.require_workspace()?;
    let other = create!(Company {
        workspace_id: outsider.require_workspace()?,
        name: "Other"
    })
    .await?;

    app.post("/crm/companies")
        .acting_as(&editor)
        .form([("name", "First Company")])
        .await
        .assert_redirect_to("/crm/companies");
    let company = Company::query()
        .filter(Company::workspace_id.eq(workspace_id))
        .first_or_fail()
        .await?;

    for (company_id, status) in [(other.id, 404), (company.id, 302)] {
        app.post("/crm/contacts")
            .acting_as(&editor)
            .json(json!({ "name": "Ada", "email": "ada@example.test", "company_id": company_id }))
            .await
            .assert_status(status);
    }
    app.assert_database_count("contacts", 1).await;
    app.assert_database_has(
        "contacts",
        json!({ "workspace_id": workspace_id, "company_id": company.id }),
    )
    .await;
    let contact = Contact::query()
        .filter(Contact::workspace_id.eq(workspace_id))
        .first_or_fail()
        .await?;
    let url = format!("/crm/contacts/{}", contact.id);

    for (company_id, status, expected) in [
        (Some(other.id), 404, Some(company.id)),
        (None, 302, None),
        (Some(company.id), 302, Some(company.id)),
    ] {
        app.patch(&url)
            .acting_as(&editor)
            .json(json!({ "name": "Ada", "email": "ada@example.test", "company_id": company_id }))
            .await
            .assert_status(status);
        assert_eq!(Contact::find_or_fail(contact.id).await?.company_id, expected);
    }

    Ok(())
}

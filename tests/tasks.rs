mod support;

use app::models::Task;
use laravel::testing::prelude::*;
use support::member;

#[laravel::test]
async fn tasks_sort_by_due_date_and_can_be_completed_twice(app: Application) -> laravel::Result<()> {
    let editor = member("North", true).await?;
    for (title, due_on) in [("Later", "2027-01-15"), ("First", "2027-01-12")] {
        app.post("/crm/tasks")
            .acting_as(&editor)
            .form([("title", title), ("due_on", due_on)])
            .await
            .assert_redirect_to("/crm/tasks");
    }
    app.get("/crm/tasks")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("tasks.0.title", "First");

    let task = Task::query().filter(Task::title.eq("First")).first_or_fail().await?;
    let url = format!("/crm/tasks/{}/completion", task.id);
    app.post(&url).acting_as(&editor).await.assert_redirect_to("/crm/tasks");
    let completed_at = Task::find_or_fail(task.id).await?.completed_at;
    assert!(completed_at.is_some());
    app.post(&url).acting_as(&editor).await.assert_redirect_to("/crm/tasks");
    assert_eq!(Task::find_or_fail(task.id).await?.completed_at, completed_at);
    Ok(())
}

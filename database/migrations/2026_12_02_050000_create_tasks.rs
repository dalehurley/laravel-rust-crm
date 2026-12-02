use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.foreign_id("workspace_id").constrained().cascade_on_delete();
            table.string("title");
            table.date("due_on");
            table.timestamp("completed_at").nullable();
            table.timestamps();
            table.index(["workspace_id", "due_on", "id"]);
        })
        .await
}

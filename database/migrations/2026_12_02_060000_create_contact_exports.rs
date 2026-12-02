use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("contact_exports", |table| {
            table.id();
            table.foreign_id("workspace_id").constrained().cascade_on_delete();
            table.text("contents");
            table.timestamp("generated_at");
            table.unique(["workspace_id"]);
        })
        .await
}

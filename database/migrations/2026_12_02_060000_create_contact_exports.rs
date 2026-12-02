use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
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

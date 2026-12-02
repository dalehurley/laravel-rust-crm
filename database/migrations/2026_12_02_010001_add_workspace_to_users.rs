use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.foreign_id("workspace_id").nullable().constrained().null_on_delete();
            table.boolean("can_edit").default(false);
        })
        .await
}

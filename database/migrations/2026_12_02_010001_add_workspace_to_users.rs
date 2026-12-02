use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.foreign_id("workspace_id").nullable().constrained().null_on_delete();
            table.boolean("can_edit").default(false);
        })
        .await
}

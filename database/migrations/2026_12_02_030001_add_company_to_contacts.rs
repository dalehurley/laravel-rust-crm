use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("contacts", |table| {
            table.foreign_id("company_id").nullable().constrained().null_on_delete();
        })
        .await
}

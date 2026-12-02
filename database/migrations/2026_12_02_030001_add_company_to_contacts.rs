use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("contacts", |table| {
            table.foreign_id("company_id").nullable().constrained().null_on_delete();
        })
        .await
}

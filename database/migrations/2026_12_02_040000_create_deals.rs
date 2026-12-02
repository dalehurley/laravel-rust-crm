use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("deals", |table| {
            table.id();
            table.foreign_id("workspace_id").constrained().cascade_on_delete();
            table.string("name");
            table.big_integer("amount_cents");
            table.string("stage");
            table.timestamps();
            table.index(["workspace_id", "id"]);
        })
        .await
}

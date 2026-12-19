use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("settings", |table| {
            table.id();
            table.string("domain");
            table.string("key").unique();
            table.string("value").default("").nullable();
            table.string("description").nullable();
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await
}

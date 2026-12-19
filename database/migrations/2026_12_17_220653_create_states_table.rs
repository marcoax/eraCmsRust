use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("states", |table| {
            table.id();
            table.foreign_id("country_id").constrained().restrict_on_delete();
            table.string("title");
            table.boolean("is_active").default(true);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.index(["country_id"]);
        })
        .await
}

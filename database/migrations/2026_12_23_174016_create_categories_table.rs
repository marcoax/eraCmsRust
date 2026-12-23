use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await?;

    tx.schema()
        .create("category_translations", |table| {
            table.id();
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.string("locale").length(10);
            table.string("title");
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["category_id", "locale"]);
        })
        .await
}

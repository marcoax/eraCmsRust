use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tags", |table| {
            table.id();
            table.string("slug").nullable().unique();
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await?;

    tx.schema()
        .create("tag_translations", |table| {
            table.id();
            table.foreign_id("tag_id").constrained().cascade_on_delete();
            table.string("locale");
            table.string("title");
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["tag_id", "locale"]);
        })
        .await
}

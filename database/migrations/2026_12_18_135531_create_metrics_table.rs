use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("metrics", |table| {
            table.id();
            table.integer("value");
            table.string("unit").length(10).nullable();
            table.integer("sort").nullable();
            table.boolean("is_active").default(true);
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await?;

    tx.schema()
        .create("metric_translations", |table| {
            table.id();
            table.foreign_id("metric_id").constrained().cascade_on_delete();
            table.string("locale").length(10);
            table.string("title");
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["metric_id", "locale"]);
        })
        .await
}

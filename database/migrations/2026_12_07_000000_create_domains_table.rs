use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("domains", |table| {
            table.id();
            table.string("domain").length(100);
            table.text("value");
            table.integer("sort").default(0);
            table.check("domains_sort_non_negative", col("sort").ge(0));
            table.boolean("is_active").default(true);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.index(["domain", "sort"]);
        })
        .await?;

    tx.schema()
        .create("domain_translations", |table| {
            table.id();
            table.foreign_id("domain_id").constrained().cascade_on_delete();
            table.string("locale").length(10);
            table.string("title");
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["domain_id", "locale"]);
        })
        .await
}

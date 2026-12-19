use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("socials", |table| {
            table.id();
            table.string("title");
            table.text("description").nullable();
            table.string("icon").nullable();
            table
                .foreign_id("image_media_id")
                .nullable()
                .references("media")
                .null_on_delete();
            table.string("link").nullable();
            table.integer("sort").nullable();
            table.boolean("is_active").default(true);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["image_media_id"]);
        })
        .await
}

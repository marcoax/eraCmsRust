use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("media", |table| {
            table.id();
            table.string("collection_name");
            table.string("disk");
            table.string("file_name");
            table.string("file_ext").length(10);
            table.big_integer("size");
            table.string("mime_type").nullable();
            table.string("original_name");
            table.integer("width").nullable();
            table.integer("height").nullable();
            table.string("owner_section").nullable();
            table.big_integer("owner_id").nullable();
            table.string("lang").length(10).nullable();
            table
                .foreign_id("media_category_id")
                .nullable()
                .references("domains")
                .null_on_delete();
            table.integer("sort").nullable();
            table.boolean("is_active").default(true);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["disk", "file_name"]);
            table.index(["owner_section", "owner_id"]);
        })
        .await?;

    tx.schema()
        .create("media_translations", |table| {
            table.id();
            table.foreign_id("media_id").references("media").cascade_on_delete();
            table.string("locale").length(10);
            table.string("title");
            table.string("alt").nullable();
            table.text("description").nullable();
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["media_id", "locale"]);
        })
        .await
}

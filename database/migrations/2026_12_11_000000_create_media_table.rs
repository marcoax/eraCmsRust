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
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["disk", "file_name"]);
        })
        .await?;

    tx.schema()
        .alter("articles", |table| {
            table
                .foreign_id("image_media_id")
                .nullable()
                .references("media")
                .null_on_delete();
            table
                .foreign_id("doc_media_id")
                .nullable()
                .references("media")
                .null_on_delete();

            table.unique(["image_media_id"]);
            table.unique(["doc_media_id"]);
        })
        .await
}

use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("faqs", |table| {
            table.id();
            table
                .foreign_id("image_media_id")
                .nullable()
                .references("media")
                .null_on_delete();
            table.unique(["image_media_id"]);
            table.integer("sort").nullable();
            table.boolean("is_active").default(true);
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await?;

    tx.schema()
        .create("faq_translations", |table| {
            table.id();
            table.foreign_id("faq_id").constrained().cascade_on_delete();
            table.string("locale").length(10);
            table.string("title");
            table.text("description").nullable();
            table.string("slug").nullable();
            table.string("seo_title").nullable();
            table.string("seo_description").nullable();
            table.boolean("seo_no_index").default(false);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["faq_id", "locale"]);
            table.unique(["locale", "slug"]);
        })
        .await
}

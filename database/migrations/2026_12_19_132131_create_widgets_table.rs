use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("widgets", |table| {
            table.id();
            table.string("code").nullable().unique();
            table
                .foreign_id("image_media_id")
                .nullable()
                .references("media")
                .null_on_delete();
            table.unique(["image_media_id"]);
            table.string("icon").nullable();
            table.boolean("is_active").default(true);
            table.boolean("is_one_time").default(false);
            table.date("date_start").nullable();
            table.date("date_end").nullable();
            table.integer("sort").nullable();
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await?;

    tx.schema()
        .create("widget_translations", |table| {
            table.id();
            table.foreign_id("widget_id").constrained().cascade_on_delete();
            table.string("locale").length(10);
            table.string("title");
            table.string("subtitle").nullable();
            table.string("btn_title").nullable();
            table.text("description").nullable();
            table.string("link").nullable();
            table.string("slug").nullable();
            table.string("seo_title").nullable();
            table.string("seo_description").nullable();
            table.boolean("seo_no_index").default(false);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["widget_id", "locale"]);
            table.unique(["locale", "slug"]);
        })
        .await
}

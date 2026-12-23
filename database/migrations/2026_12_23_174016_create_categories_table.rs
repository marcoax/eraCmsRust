use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.id();
            table
                .foreign_id("parent_id")
                .nullable()
                .references("categories")
                .null_on_delete();
            table
                .foreign_id("image_media_id")
                .nullable()
                .references("media")
                .null_on_delete();
            table.unique(["image_media_id"]);
            table.integer("sort").nullable();
            table.check("categories_sort_non_negative", col("sort").ge(0));
            table.boolean("is_active").default(true);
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
            table.string("slug").nullable();
            table.text("description").nullable();
            table.string("seo_title").nullable();
            table.string("seo_description").nullable();
            table.boolean("seo_no_index").default(false);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["category_id", "locale"]);
            table.unique(["locale", "slug"]);
        })
        .await
}

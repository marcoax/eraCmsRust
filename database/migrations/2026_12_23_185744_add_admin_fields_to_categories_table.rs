use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("categories", |table| {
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
        })
        .await?;

    tx.schema()
        .alter("category_translations", |table| {
            table.string("slug").nullable();
            table.text("description").nullable();
            table.string("seo_title").nullable();
            table.string("seo_description").nullable();
            table.boolean("seo_no_index").default(false);
            table.unique(["locale", "slug"]);
        })
        .await
}

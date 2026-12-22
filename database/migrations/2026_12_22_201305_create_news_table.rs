use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("news", |table| {
            table.id();
            table.date("published_at").nullable();
            table.string("link").nullable();
            table.string("video").nullable();
            for column in ["image_media_id", "doc_media_id"] {
                table.foreign_id(column).nullable().references("media").null_on_delete();
                table.unique([column]);
            }
            table.integer("sort").nullable();
            table.check("news_sort_non_negative", col("sort").ge(0));
            table.boolean("is_active").default(true);
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await?;

    tx.schema()
        .create("news_translations", |table| {
            table.id();
            table.foreign_id("news_id").references("news").cascade_on_delete();
            table.string("locale").length(10);
            table.string("title");
            table.string("subtitle").nullable();
            table.string("slug").nullable();
            table.text("description").nullable();
            table.string("seo_title").nullable();
            table.string("seo_description").nullable();
            table.boolean("seo_no_index").default(false);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["news_id", "locale"]);
            table.unique(["locale", "slug"]);
        })
        .await?;

    tx.schema()
        .create("news_tag", |table| {
            table.foreign_id("news_id").references("news").cascade_on_delete();
            table.foreign_id("tag_id").constrained().cascade_on_delete();
            table.primary(["news_id", "tag_id"]);
        })
        .await
}

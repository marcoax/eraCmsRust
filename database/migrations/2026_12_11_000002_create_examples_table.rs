use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("examples", |table| {
            table.id();
            for column in ["article_id", "article_2_id", "article_3_id"] {
                table
                    .foreign_id(column)
                    .nullable()
                    .references("articles")
                    .null_on_delete();
            }
            for column in ["image_media_id", "image_crop_media_id", "doc_media_id"] {
                table.foreign_id(column).nullable().references("media").null_on_delete();
                table.unique([column]);
            }
            for column in ["date", "date_start", "date_end"] {
                table.date(column).nullable();
            }
            table.time("time").nullable();
            table.decimal("lat", 10, 7).nullable();
            table.decimal("lng", 10, 7).nullable();
            table.text("code").nullable();
            table.string("color").length(7).nullable();
            table.string("link").nullable();
            table.integer("sort").default(0);
            table.check("examples_sort_non_negative", col("sort").ge(0));
            table.boolean("is_active").default(true);
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await?;
    tx.schema()
        .create("example_translations", |table| {
            table.id();
            table.foreign_id("example_id").constrained().cascade_on_delete();
            table.string("locale").length(10);
            table.string("title");
            table.string("slug").nullable();
            table.text("description").nullable();
            table.text("description_2").nullable();
            table.string("seo_title").nullable();
            table.string("seo_description").nullable();
            table.boolean("seo_no_index").default(false);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["example_id", "locale"]);
            table.unique(["locale", "slug"]);
        })
        .await?;
    tx.schema()
        .create("example_article", |table| {
            table.foreign_id("example_id").constrained().cascade_on_delete();
            table.foreign_id("article_id").constrained().cascade_on_delete();
            table.primary(["example_id", "article_id"]);
        })
        .await
}

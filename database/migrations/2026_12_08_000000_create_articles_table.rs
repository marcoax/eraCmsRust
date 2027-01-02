use laravel::db::{AssertSqlSafe, Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("articles", |table| {
            table.id();
            table
                .foreign_id("parent_id")
                .nullable()
                .references("articles")
                .restrict_on_delete();
            table.big_integer("template_id").nullable();
            table.string("color").length(7).nullable();
            table.string("link").nullable();
            table.string("video").nullable();
            table.integer("sort").default(0);
            table.check("articles_sort_non_negative", col("sort").ge(0));
            table.boolean("is_active").default(false);
            table.boolean("top_menu").default(true);
            table.boolean("footer_menu").default(false);
            table.boolean("ignore_slug_translation").default(false);
            for column in ["image_media_id", "doc_media_id"] {
                table
                    .foreign_id(column)
                    .nullable()
                    .references("media")
                    .null_on_delete();
                table.unique([column]);
            }
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await?;

    tx.schema()
        .create("article_translations", |table| {
            table.id();
            table.foreign_id("article_id").constrained().cascade_on_delete();
            // A copy of the Article's parent, for the slug indexes.
            table.big_integer("parent_id").nullable();
            table.string("locale").length(10);
            table.string("title");
            table.string("menu_title").nullable();
            table.string("subtitle").nullable();
            table.string("slug").nullable();
            table.text("abstract").nullable();
            table.text("description").nullable();
            table.string("seo_title").nullable();
            table.string("seo_description").nullable();
            table.boolean("seo_no_index").default(false);
            table.timestamp("created_at");
            table.timestamp("updated_at");

            table.unique(["article_id", "locale"]);
        })
        .await?;

    // A slug is unique per locale among the Articles with the same parent, the roots included.
    tx.query(AssertSqlSafe(
        "CREATE UNIQUE INDEX article_translations_locale_slug_root_unique \
         ON article_translations (locale, slug) WHERE parent_id IS NULL",
    ))
    .statement()
    .await?;
    tx.query(AssertSqlSafe(
        "CREATE UNIQUE INDEX article_translations_locale_parent_slug_unique \
         ON article_translations (locale, parent_id, slug) WHERE parent_id IS NOT NULL",
    ))
    .statement()
    .await
    .map(drop)
}

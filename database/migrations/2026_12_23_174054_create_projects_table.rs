use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("projects", |table| {
            table.id();
            table.foreign_id("category_id").nullable().constrained().null_on_delete();
            for column in ["image_media_id", "doc_media_id"] {
                table.foreign_id(column).nullable().references("media").null_on_delete();
                table.unique([column]);
            }
            table.string("video").nullable();
            table.integer("sort").nullable();
            table.check("projects_sort_non_negative", col("sort").ge(0));
            table.boolean("is_active").default(true);
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await?;

    tx.schema()
        .create("project_translations", |table| {
            table.id();
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.string("locale").length(10);
            table.string("title");
            table.string("slug").nullable();
            table.string("subtitle").nullable();
            table.text("abstract").nullable();
            table.text("description").nullable();
            table.string("permalink").nullable();
            table.string("seo_title").nullable();
            table.string("seo_description").nullable();
            table.boolean("seo_no_index").default(false);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["project_id", "locale"]);
            table.unique(["locale", "slug"]);
        })
        .await?;

    tx.schema()
        .create("project_tag", |table| {
            table.foreign_id("project_id").constrained().cascade_on_delete();
            table.foreign_id("tag_id").constrained().cascade_on_delete();
            table.primary(["project_id", "tag_id"]);
        })
        .await
}

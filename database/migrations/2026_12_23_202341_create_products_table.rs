use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.foreign_id("category_id").nullable().constrained().null_on_delete();
            table.string("code").nullable().unique();
            table.string("ean13").length(13).nullable().unique();
            table.decimal("price", 10, 2).nullable();
            table.decimal("full_price", 10, 2).nullable();
            for column in ["image_media_id", "doc_media_id"] {
                table.foreign_id(column).nullable().references("media").null_on_delete();
                table.unique([column]);
            }
            table.string("video").nullable();
            for column in ["quantity", "quantity_step", "min_quantity"] {
                table.integer(column).default(1);
            }
            table.integer("max_quantity").nullable();
            table.integer("sort").nullable();
            table.check("products_price_non_negative", col("price").ge(0));
            table.check("products_full_price_non_negative", col("full_price").ge(0));
            table.check("products_quantity_non_negative", col("quantity").ge(0));
            table.check("products_quantity_step_non_negative", col("quantity_step").ge(0));
            table.check("products_min_quantity_non_negative", col("min_quantity").ge(0));
            table.check("products_max_quantity_non_negative", col("max_quantity").ge(0));
            table.check("products_sort_non_negative", col("sort").ge(0));
            table.boolean("on_sale").default(false);
            table.boolean("is_active").default(true);
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await?;

    tx.schema()
        .create("product_translations", |table| {
            table.id();
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.string("locale").length(10);
            table.string("title");
            table.string("slug").nullable();
            table.string("subtitle").nullable();
            table.text("description").nullable();
            table.string("permalink").nullable();
            table.string("seo_title").nullable();
            table.string("seo_description").nullable();
            table.boolean("seo_no_index").default(false);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.unique(["product_id", "locale"]);
            table.unique(["locale", "slug"]);
        })
        .await
}

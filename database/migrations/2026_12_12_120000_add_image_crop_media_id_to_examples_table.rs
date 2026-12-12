use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("examples", |table| {
            table
                .foreign_id("image_crop_media_id")
                .nullable()
                .references("media")
                .null_on_delete();
            table.unique(["image_crop_media_id"]);
        })
        .await
}

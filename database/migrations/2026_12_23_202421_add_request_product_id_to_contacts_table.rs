use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("contacts", |table| {
            table
                .foreign_id("request_product_id")
                .nullable()
                .references("products")
                .null_on_delete();
        })
        .await
}

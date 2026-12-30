use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("newsletters", |table| {
            table.id();
            table.string("locale").length(10);
            table.string("email");
            table.string("coupon_code").length(20).nullable();
            table.timestamp("created_at");
            table.timestamp("updated_at");
        })
        .await
}

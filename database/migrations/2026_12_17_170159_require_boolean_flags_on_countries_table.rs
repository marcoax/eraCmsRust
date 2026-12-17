use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("countries", |table| {
            table.boolean("eu").default(false).change();
            table.boolean("is_active").default(true).change();
        })
        .await
}

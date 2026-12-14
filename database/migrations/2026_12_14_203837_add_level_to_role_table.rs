use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("roles", |table| {
            table.integer("level").nullable();
        })
        .await
}

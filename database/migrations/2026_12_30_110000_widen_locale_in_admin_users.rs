use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("admin_users", |table| {
            table.string("locale").default("en").change();
        })
        .await
}

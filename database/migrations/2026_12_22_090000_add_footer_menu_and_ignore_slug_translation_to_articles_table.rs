use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("articles", |table| {
            table.boolean("footer_menu").default(false);
            table.boolean("ignore_slug_translation").default(false);
        })
        .await
}

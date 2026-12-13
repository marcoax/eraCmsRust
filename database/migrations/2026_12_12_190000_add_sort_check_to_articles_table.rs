use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("articles", |table| {
            table.check("articles_sort_non_negative", col("sort").ge(0));
        })
        .await
}

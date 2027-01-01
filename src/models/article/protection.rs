use laravel::db;

use super::Article;
use crate::models::lock_table_writes;

/// Runs `write` in a transaction of up to three attempts, each taking the Article write lock first: ancestors,
/// sibling order and available slugs read by `write` stay as they are until it ends.
pub(in crate::models) async fn with_article_write_lock<T>(
    write: impl AsyncFnOnce() -> laravel::Result<T> + Clone,
) -> laravel::Result<T> {
    db::transaction_with_attempts(3, async move |_| {
        lock_table_writes::<Article>().await?;
        write().await
    })
    .await
}

use laravel::db::{AssertSqlSafe, Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_column("article_translations", "parent_id").await? {
        return Ok(());
    }
    tx.schema()
        .alter("article_translations", |table| {
            table.big_integer("parent_id").nullable();
            table.drop_unique(["locale", "slug"]);
        })
        .await?;

    // A slug is unique per locale among the Articles with the same parent, the roots included.
    tx.query(AssertSqlSafe(
        "CREATE UNIQUE INDEX article_translations_locale_slug_root_unique \
         ON article_translations (locale, slug) WHERE parent_id IS NULL",
    ))
    .statement()
    .await?;
    tx.query(AssertSqlSafe(
        "CREATE UNIQUE INDEX article_translations_locale_parent_slug_unique \
         ON article_translations (locale, parent_id, slug) WHERE parent_id IS NOT NULL",
    ))
    .statement()
    .await
    .map(drop)
}

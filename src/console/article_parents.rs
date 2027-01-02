use laravel::console::{Console, command};

/// Fill the parent of existing Article translations after migrating to full Article paths.
#[command("eracms:backfill-article-parents")]
async fn backfill_article_parents(console: &mut Console) -> laravel::Result<()> {
    let count = crate::seeders::backfill_article_parents().await?;
    console.line(format!("Article translations updated: {count}"));
    Ok(())
}

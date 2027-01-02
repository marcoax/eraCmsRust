use laravel::db;
use laravel::model::update;
use laravel::validation::InvalidInput;

use super::slug::is_reserved_slug;
use super::{Article, ArticleTranslation};
use crate::config::website_locales::WebsiteLocales;
use crate::models::lock_table_writes;
use crate::models::translated_text::{reject_taken_slug, slug_field};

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

impl Article {
    /// Moving a nested Article with a reserved slug to the root of a single-language site is refused.
    pub(super) async fn reject_reserved_at_root(&self, new_parent: Option<u64>) -> laravel::Result<()> {
        if new_parent.is_some() || self.parent_id.is_none() {
            return Ok(());
        }
        if laravel::config().section::<WebsiteLocales>().is_multilingual() {
            return Ok(());
        }
        let texts = ArticleTranslation::query()
            .filter(ArticleTranslation::article_id.eq(self.id))
            .get()
            .await?;
        if let Some(text) = texts
            .iter()
            .find(|text| text.slug.as_deref().is_some_and(is_reserved_slug))
        {
            return Err(InvalidInput::new()
                .with(slug_field(&text.locale), "form.slugReserved")
                .into());
        }

        Ok(())
    }

    /// Keeps the copy of the parent in every translation current, including locales the submission left out.
    pub(super) async fn sync_translation_parents(&self, new_parent: Option<u64>) -> laravel::Result<()> {
        let texts = ArticleTranslation::query()
            .filter(ArticleTranslation::article_id.eq(self.id))
            .get()
            .await?;
        for mut text in texts {
            if text.parent_id == new_parent {
                continue;
            }
            let field = slug_field(&text.locale);
            update!(text { parent_id: new_parent })
                .await
                .map_err(|error| reject_taken_slug(error, &field))?;
        }

        Ok(())
    }
}

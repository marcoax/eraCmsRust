use laravel::errors::Status;
use laravel::validation::InvalidInput;

use super::{Article, ArticleTranslation, HOME_SLUG};

/// Home stays on the website and cannot be deleted.
#[derive(Debug, thiserror::Error, Status)]
#[error("Home cannot be deleted.")]
#[status(409)]
pub struct ArticleHomeProtected;

impl Article {
    /// Whether `id` is Home: a root Article with a text whose slug is `home`.
    pub(crate) async fn id_is_home(id: u64) -> laravel::Result<bool> {
        ArticleTranslation::query()
            .filter(ArticleTranslation::article_id.eq(id) & ArticleTranslation::slug.eq(HOME_SLUG))
            .has_where(ArticleTranslation::article, Article::parent_id.is_null())
            .exists()
            .await
    }

    pub(crate) async fn is_home(&self) -> laravel::Result<bool> {
        Ok(self.parent_id.is_none() && self.has_home_slug().await?)
    }

    pub(super) async fn has_home_slug(&self) -> laravel::Result<bool> {
        ArticleTranslation::query()
            .filter(ArticleTranslation::article_id.eq(self.id) & ArticleTranslation::slug.eq(HOME_SLUG))
            .exists()
            .await
    }

    /// Refuses a Home Article as a parent.
    pub(crate) async fn reject_home_parent(parent_id: Option<u64>) -> laravel::Result<()> {
        let Some(parent_id) = parent_id else {
            return Ok(());
        };
        if Self::id_is_home(parent_id).await? {
            return Err(InvalidInput::new().with("parent_id", "form.homeCannotBeParent").into());
        }

        Ok(())
    }
}

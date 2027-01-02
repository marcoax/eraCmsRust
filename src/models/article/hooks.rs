use laravel::errors::Status;
use laravel::model::{Changes, Hooks};
use laravel::validation::InvalidInput;

use super::{Article, ArticleHomeProtected, HOME_SLUG};
use crate::models::HasTree;

#[derive(Debug, thiserror::Error, Status)]
#[error("An Article with children cannot be deleted.")]
#[status(409)]
pub struct ArticleHasChildren;

impl Hooks for Article {
    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        if changes.has(Article::is_active)
            && !self.is_active
            && *changes.old(Article::is_active)
            && self.is_home().await?
        {
            return Err(InvalidInput::new()
                .with("is_active", "form.homeCannotDeactivate")
                .into());
        }
        if changes.has(Article::parent_id)
            && self.parent_id.is_some()
            && changes.old(Article::parent_id).is_none()
            && self.has_home_slug().await?
        {
            return Err(InvalidInput::new().with("parent_id", "form.homeCannotMove").into());
        }

        Ok(())
    }

    async fn deleting(&self) -> laravel::Result<()> {
        if self.is_home().await? {
            return Err(ArticleHomeProtected.into());
        }
        if self.has_children().await? {
            return Err(ArticleHasChildren.into());
        }

        Ok(())
    }
}

impl Article {
    async fn has_home_slug(&self) -> laravel::Result<bool> {
        super::ArticleTranslation::query()
            .filter(super::ArticleTranslation::article_id.eq(self.id) & super::ArticleTranslation::slug.eq(HOME_SLUG))
            .exists()
            .await
    }
}

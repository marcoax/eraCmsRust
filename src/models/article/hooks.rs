use laravel::errors::Status;
use laravel::model::Hooks;

use super::{Article, ArticleBuilder};

#[derive(Debug, thiserror::Error, Status)]
#[error("An Article with children cannot be deleted.")]
#[status(409)]
pub struct ArticleHasChildren;

impl Hooks for Article {
    async fn deleting(&self) -> laravel::Result<()> {
        if Article::query().children_of(Some(self.id)).exists().await? {
            return Err(ArticleHasChildren.into());
        }

        Ok(())
    }
}

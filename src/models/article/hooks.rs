use laravel::model::Hooks;

use super::{Article, ArticleHasChildren, sits_under};

impl Hooks for Article {
    async fn deleting(&self) -> laravel::Result<()> {
        let has_children = Article::query().filter(sits_under(Some(self.id))).exists().await?;

        if has_children {
            return Err(ArticleHasChildren.into());
        }

        Ok(())
    }
}

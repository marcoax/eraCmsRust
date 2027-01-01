use laravel::validation::InvalidInput;

use super::{Article, ArticleBuilder};
use crate::admin_form::{TreeNode, ancestors_from};
use crate::models::TranslationBuilder;

impl Article {
    /// The Articles with a Primary Locale title, by title then id, for the parent tree and the flat Article options.
    pub(in crate::models) async fn tree_nodes() -> laravel::Result<Vec<TreeNode>> {
        let nodes = Article::query()
            .titles_with((Article::parent_id, Article::sort))
            .await?
            .into_iter()
            .map(|(id, title, parent_id, sort)| TreeNode {
                id,
                parent_id,
                sort,
                title,
            })
            .collect();

        Ok(nodes)
    }
}

pub(super) async fn sort_after_children_of(parent_id: Option<u64>) -> laravel::Result<i32> {
    let last: Option<i32> = Article::query().children_of(parent_id).max(Article::sort).await?;

    let Some(last) = last else {
        return Ok(0);
    };

    last.checked_add(1)
        .ok_or_else(|| InvalidInput::new().with("sort", "form.siblingSortUnavailable").into())
}

pub(super) async fn reject_missing_parent(parent_id: Option<u64>) -> laravel::Result<()> {
    let Some(parent_id) = parent_id else {
        return Ok(());
    };

    if Article::find(parent_id).await?.is_none() {
        return Err(rejected_parent("form.invalidParent"));
    }

    Ok(())
}

/// Refuses a parent that is the Article itself or one of its descendants.
pub(super) async fn reject_parent_cycle(id: u64, parent_id: Option<u64>) -> laravel::Result<()> {
    let parent_of = async |id| Ok(Article::find(id).await?.and_then(|ancestor| ancestor.parent_id));
    if ancestors_from(parent_id, parent_of).await?.contains(&id) {
        return Err(rejected_parent("form.parentCycle"));
    }

    Ok(())
}

fn rejected_parent(message: &str) -> laravel::Error {
    InvalidInput::new().with("parent_id", message).into()
}

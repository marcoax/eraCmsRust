use std::cmp::Reverse;
use std::collections::HashMap;

use laravel::prelude::*;

use crate::http::handlers::admin::Notice;
use crate::models::{Article, ArticleHasChildren};

/// The Articles the Admin User selected on one page of the list.
#[laravel::input]
#[validate(anyone)]
pub struct ArticleSelection {
    #[validate(required, max_items(500))]
    ids: Vec<u64>,
}

/// Deletes every selected Article that can be deleted, children before their parents.
///
/// An id that no longer exists is already gone, so it counts neither as deleted nor as refused.
pub async fn destroy(Valid(selection): Valid<ArticleSelection>) -> laravel::Result<Redirect> {
    let articles = Article::query().filter(Article::id.is_in(&selection.ids)).get().await?;
    let found = articles.len();
    let mut deleted = 0;

    for article in children_first(articles) {
        match article.delete().await {
            Ok(_) => deleted += 1,
            Err(error) if error.is::<ArticleHasChildren>() => {}
            Err(error) => return Err(error),
        }
    }

    let failed = found - deleted;
    if failed == 0 {
        Notice::success("dialog.deletedItems").with("count", deleted).flash()?;
    } else {
        Notice::error("dialog.deletedPartially")
            .with("deleted", deleted)
            .with("failed", failed)
            .flash()?;
    }

    Ok(Redirect::back())
}

/// Orders the selection deepest first, counting only selected ancestors, so each parent comes after its selected children.
fn children_first(mut articles: Vec<Article>) -> Vec<Article> {
    let parents: HashMap<u64, Option<u64>> = articles.iter().map(|article| (article.id, article.parent_id)).collect();
    let depth = |mut id: u64| {
        let mut depth = 0;
        while let Some(Some(parent_id)) = parents.get(&id) {
            if !parents.contains_key(parent_id) || depth >= parents.len() {
                break;
            }
            depth += 1;
            id = *parent_id;
        }
        depth
    };

    articles.sort_by_cached_key(|article| Reverse(depth(article.id)));

    articles
}

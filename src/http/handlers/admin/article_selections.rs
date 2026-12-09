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
pub async fn destroy(Valid(selection): Valid<ArticleSelection>) -> laravel::Result<Redirect> {
    let mut pending = Article::query().filter(Article::id.is_in(&selection.ids)).get().await?;
    let mut deleted = 0;

    // A parent becomes deletable once its selected children are gone, so retry until a round deletes nothing...
    loop {
        let before = pending.len();
        let mut kept = Vec::new();
        for article in pending {
            match article.clone().delete().await {
                Ok(_) => deleted += 1,
                Err(error) if error.is::<ArticleHasChildren>() => kept.push(article),
                Err(error) => return Err(error),
            }
        }
        pending = kept;
        if pending.is_empty() || pending.len() == before {
            break;
        }
    }

    let failed = selection.ids.len() - deleted;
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

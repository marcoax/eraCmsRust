use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::admin::Notice;
use crate::models::Article;

/// What the list changes in a row: `is_active` from the switch, `sort` from its input.
#[laravel::input]
#[validate(anyone)]
pub struct ArticleListChange {
    is_active: Option<bool>,
    #[validate(regex(r"\A[0-9]+\z").message("list.sortInvalid"))]
    sort: Option<String>,
}

pub async fn update(mut article: Article, Valid(change): Valid<ArticleListChange>) -> laravel::Result<Redirect> {
    match (change.is_active, change.sort) {
        (Some(is_active), _) => update!(article { is_active: is_active }).await?,
        (None, Some(sort)) => {
            let Ok(sort) = sort.parse::<i32>() else {
                invalid!(sort => "list.sortInvalid");
            };
            update!(article { sort: sort }).await?
        }
        (None, None) => invalid!(sort => "list.sortInvalid"),
    };

    Notice::success("message.dataUpdated").flash()?;

    Ok(Redirect::back())
}

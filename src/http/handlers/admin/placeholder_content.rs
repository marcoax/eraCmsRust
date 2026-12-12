use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::admin_list::AdminList;
use crate::models::{AdminUser, Article, TextSize};

#[laravel::input]
pub struct PlaceholderItem {
    size: TextSize,
}

impl ValidatesRequest for PlaceholderItem {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        let Some(user) = request.user::<AdminUser>().await? else {
            return Ok(false);
        };
        Ok(Article::LIST.can_generate_placeholder_content(&user))
    }
}

pub async fn store(Valid(input): Valid<PlaceholderItem>) -> laravel::Result<Json<u64>> {
    let article = Article::compose_placeholder(input.size).await?;
    Ok(Json(article.id))
}

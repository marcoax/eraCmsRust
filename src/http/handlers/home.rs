use laravel::inertia::{self, Page, props};

use crate::models::Article;

pub async fn show() -> laravel::Result<Page> {
    let article = Article::home().first_or_fail().await?;
    let text = &article.translation;

    Ok(inertia::render(
        "Home",
        props! {
            "article.title" => &text.title,
            "article.subtitle" => &text.subtitle,
            "article.description" => &text.description,
        },
    ))
}

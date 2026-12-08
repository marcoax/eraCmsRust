use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

use crate::models::Article;

pub async fn show() -> laravel::Result<Page> {
    let Some(article) = Article::home().first().await? else {
        return Ok(coming_soon());
    };

    let text = &article.translation;
    let subtitle = text.subtitle.as_deref().filter(|subtitle| !subtitle.trim().is_empty());

    head::merge(Head::new().title(&text.title));

    Ok(inertia::render(
        "Home",
        props! {
            "article.title" => &text.title,
            if let Some(subtitle) = subtitle {
                "article.subtitle" => subtitle,
            }
            "article.description" => &text.description,
        },
    ))
}

fn coming_soon() -> Page {
    inertia::render("ComingSoon", props! { year => laravel::now().year() })
}

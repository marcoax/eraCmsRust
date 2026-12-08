use laravel::head::{self, Head, Robots};
use laravel::inertia::{self, Page, props};

use crate::models::{Article, drop_blank};

pub async fn show() -> laravel::Result<Page> {
    let Some(article) = Article::home().first().await? else {
        return Ok(coming_soon());
    };

    let text = &article.translation;
    let subtitle = drop_blank(text.subtitle.as_deref());
    let description = drop_blank(text.description.as_deref());

    head::merge(Head::new().title(&text.title));

    Ok(inertia::render(
        "Home",
        props! {
            "article.title" => &text.title,
            if let Some(subtitle) = subtitle {
                "article.subtitle" => subtitle,
            }
            if let Some(description) = description {
                "article.description" => description,
            }
        },
    ))
}

fn coming_soon() -> Page {
    head::merge(Head::new().exact_title("").robots([Robots::NoIndex]));

    inertia::render("ComingSoon", props! { year => laravel::now().year() })
}

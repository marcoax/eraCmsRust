use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

use crate::models::{Article, Example};

pub async fn show() -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Dashboard · eraCms"));

    Ok(inertia::render(
        "Admin/Dashboard",
        props! { "exampleCount" => Example::query().count().await?, "articleCount" => Article::query().count().await? },
    ))
}

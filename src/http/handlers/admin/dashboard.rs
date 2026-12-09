use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};

use crate::models::Article;

pub async fn show() -> laravel::Result<Page> {
    head::merge(Head::new().exact_title("Dashboard · eraCms"));

    Ok(inertia::render(
        "Admin/Dashboard",
        props! { "articleCount" => Article::query().count().await? },
    ))
}

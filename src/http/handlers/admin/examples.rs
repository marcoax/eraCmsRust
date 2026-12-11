use super::sections;
use crate::models::Example;
use laravel::head::{self, Head};
use laravel::http::Response;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde_json::json;

pub async fn index() -> laravel::Result<Response> {
    let examples = Example::query()
        .with(Example::translation)
        .order_by(Example::sort)
        .order_by(Example::id)
        .paginate(25)
        .await?;
    let mut rows = Vec::new();
    for record in examples.items() {
        rows.push(json!({
            "id": record.id,
            "title": record.translation.title,
            "slug": record.translation.slug,
            "sort": record.sort,
            "active": record.is_active,
            "editUrl": route!(sections::edit::<Example>, record.id)?,
            "deleteUrl": route!(sections::destroy::<Example>, record.id)?,
        }));
    }
    head::merge(Head::new().exact_title("Examples · eraCms"));
    Ok(inertia::render(
        "Admin/Examples/Index",
        props! {
            rows,
            page => examples.current_page(),
            lastPage => examples.last_page(),
            createUrl => route!(sections::create::<Example>)?,
            listUrl => route!(index)?,
        },
    )
    .into_response())
}

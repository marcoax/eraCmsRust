use super::{Notice, list_query, website_locales};
use crate::{
    admin_form,
    models::{Example, ExampleInput},
};
use laravel::head::{self, Head};
use laravel::http::Response;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;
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
            "editUrl": route!(edit, record.id)?,
            "deleteUrl": route!(destroy, record.id)?,
        }));
    }
    head::merge(Head::new().exact_title("Examples · eraCms"));
    Ok(inertia::render(
        "Admin/Examples/Index",
        props! {
            rows,
            page => examples.current_page(),
            lastPage => examples.last_page(),
            createUrl => route!(create)?,
            listUrl => route!(index)?,
        },
    )
    .into_response())
}

pub async fn create(request: Request) -> laravel::Result<Response> {
    head::merge(Head::new().exact_title("New · Examples · eraCms"));

    form_page(None, &request).await
}

pub async fn store(input: ValidRequest<ExampleInput>) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();
    let title = input.title.clone();

    let example = Example::save_form(None, input).await?;

    Notice::success("message.itemCreated").with("record", title).flash()?;
    let edit_url = route!(edit, example.id)?;
    Ok(Redirect::to(format!("{edit_url}{}", list_query(&request))))
}

pub async fn edit(example: Example, request: Request) -> laravel::Result<Response> {
    let example = Example::query()
        .with(Example::translation)
        .find_or_fail(example.id)
        .await?;
    head::merge(Head::new().exact_title(format!("{} · Examples · eraCms", example.translation.title)));

    form_page(Some(&example), &request).await
}

pub async fn update(example: Example, input: ValidRequest<ExampleInput>) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();

    Example::save_form(Some(example.id), input).await?;

    Notice::success("message.dataUpdated").flash()?;
    Ok(Redirect::to(request.full_url()))
}

pub async fn destroy(example: Example) -> laravel::Result<Redirect> {
    example.delete().await?;
    Notice::success("dialog.deletedItems").with("count", 1).flash()?;
    Ok(redirect!(index))
}

/// The generic admin form page drawing the Example's form declaration, as eraCms PHP `admin/edit.blade.php`.
///
/// The page's own query string is the list's, carried along to come back to the same filters, order and page.
async fn form_page(example: Option<&Example>, request: &Request) -> laravel::Result<Response> {
    let query = list_query(request);

    Ok(inertia::render(
        "Admin/Edit",
        props! {
            section => Example::SECTION,
            title => example.map(|example| example.translation.title.clone()),
            fields => admin_form::shown(Example::form_fields(example).await?, example.is_some()),
            values => Example::form_values(example).await?,
            locales => website_locales(),
            method => if example.is_some() { "put" } else { "post" },
            action => request.full_url(),
            "listUrl" => format!("{}{query}", route!(index)?),
            "createUrl" => format!("{}{query}", route!(create)?),
            "pageUrl" => None::<String>,
        },
    )
    .into_response())
}

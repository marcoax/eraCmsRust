//! The one Create and Edit flow of every Admin Section, as eraCms PHP `AdminPagesController`: the section supplies its
//! form declaration and its rules through `AdminSection`, this flow prepares the pages and handles the save.
//!
//! A page's own query string is the list's, carried along to come back to the same page, filters and order.

use laravel::head::{self, Head};
use laravel::http::Response;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::url;
use laravel::validation::ValidRequest;

use super::{Notice, list_query, website_locales};
use crate::admin_form::{self, AdminSection};

pub async fn create<S: AdminSection>(request: Request) -> laravel::Result<Response> {
    head::merge(Head::new().exact_title(format!("New · {} · eraCms", S::PAGE_TITLE)));

    form_page::<S>(None, &request).await
}

pub async fn store<S: AdminSection>(input: ValidRequest<S::Input>) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();

    let record = S::create_from_form(input).await?;

    let record = S::find_for_form(record.id()).await?;
    Notice::success("message.itemCreated")
        .with("record", record.title())
        .flash()?;
    let edit_url = url::route(edit::<S>, record.id())?;
    Ok(Redirect::to(format!("{edit_url}{}", list_query(&request))))
}

pub async fn edit<S: AdminSection>(record: Bound<S>, request: Request) -> laravel::Result<Response> {
    let record = S::find_for_form(record.id()).await?;
    head::merge(Head::new().exact_title(format!("{} · {} · eraCms", record.title(), S::PAGE_TITLE)));

    form_page(Some(&record), &request).await
}

/// Saves and stays on the edit page, keeping the list's query string it carries.
pub async fn update<S: AdminSection>(
    Bound(record): Bound<S>,
    input: ValidRequest<S::Input>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();

    record.update_from_form(input).await?;

    Notice::success("message.dataUpdated").flash()?;
    Ok(Redirect::to(request.full_url()))
}

/// Deletes from the list and goes back to it; the section's own rules may refuse, with a notice naming the record.
pub async fn destroy<S: AdminSection>(record: Bound<S>) -> laravel::Result<Redirect> {
    let record = S::find_for_form(record.id()).await?;
    let title = record.title().to_owned();

    match record.delete_record().await {
        Ok(()) => Notice::success("dialog.deletedItems").with("count", 1).flash()?,
        Err(error) => match S::refused_deletion(&error) {
            Some(label) => Notice::error(label).with("record", title).flash()?,
            None => return Err(error),
        },
    }

    Ok(Redirect::back())
}

/// The generic admin form page drawing the section's form declaration, as eraCms PHP `admin/edit.blade.php`.
async fn form_page<S: AdminSection>(record: Option<&S>, request: &Request) -> laravel::Result<Response> {
    let query = list_query(request);

    Ok(inertia::render(
        "Admin/Edit",
        props! {
            section => S::SECTION,
            title => record.map(|record| record.title().to_owned()),
            fields => admin_form::shown(S::form_fields(record).await?, record.is_some()),
            values => S::form_values(record).await?,
            locales => website_locales(),
            method => if record.is_some() { "put" } else { "post" },
            action => request.full_url(),
            "listUrl" => format!("{}{query}", S::list_url()?),
            "createUrl" => format!("{}{query}", url::route(create::<S>, ())?),
            "pageUrl" => record.and_then(S::page_url),
        },
    )
    .into_response())
}

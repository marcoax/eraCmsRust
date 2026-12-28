//! The shared Create and Edit flow for sections with a form, as in eraCms PHP `AdminPagesController`. Each supplies its
//! form declaration and its rules through `AdminForm` and its save through `AdminFormProcessor`, this flow prepares the
//! pages and handles the save.
//!
//! A page's own query string is the list's, carried along to come back to the same page, filters and order.

use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::http::Response;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::ValidRequest;

use super::{Notice, admin_label, list_query, website_locales};
use crate::admin_form::{self, AdminForm, AdminFormProcessor, delete_with_gallery, gallery_tab};
use crate::admin_list::{AdminList, Sections};
use crate::models::AdminUser;

pub async fn create<S: AdminForm>(request: Request) -> laravel::Result<Response> {
    form_page::<S>(None, &request).await
}

pub async fn store<S: AdminFormProcessor>(
    registry: Inject<Sections>,
    Authenticated(user): Authenticated<AdminUser>,
    input: ValidRequest<S::Input>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();

    let record = S::create_record(input, &user).await?;

    let record = S::find_with_title(record.id()).await?;
    Notice::success("message.itemCreated")
        .with("record", record.title())
        .flash()?;
    let section = registry.find(S::SECTION).or_abort(404)?;
    let target = match section.edit_url(&user, record.id())? {
        Some(url) => url,
        None => (section.routes.list_url)()?,
    };
    Ok(Redirect::to(format!("{target}{}", list_query(&request))))
}

pub async fn edit<S: AdminForm>(
    Authenticated(user): Authenticated<AdminUser>,
    record: Bound<S>,
    request: Request,
) -> laravel::Result<Response> {
    S::authorize_targets(&user, &[record.id()]).await?;
    let record = S::find_with_title(record.id()).await?;
    form_page(Some(&record), &request).await
}

/// Saves and stays on the edit page, keeping the list's query string it carries.
pub async fn update<S: AdminFormProcessor>(
    Authenticated(user): Authenticated<AdminUser>,
    Bound(record): Bound<S>,
    input: ValidRequest<S::Input>,
) -> laravel::Result<Redirect> {
    let (input, request) = input.into_parts();
    S::authorize_targets(&user, &[record.id()]).await?;
    record.update_from_request(input, &user, &request).await?;

    Notice::success("message.dataUpdated").flash()?;
    Ok(Redirect::to(request.full_url()))
}

/// Deletes from the list and goes back to it; the section's own rules may refuse, with a notice naming the record.
pub async fn destroy<S: AdminList>(
    Authenticated(user): Authenticated<AdminUser>,
    record: Bound<S>,
) -> laravel::Result<Redirect> {
    S::authorize_targets(&user, &[record.id()]).await?;
    let record = S::find_with_title(record.id()).await?;
    let title = record.title().to_owned();

    match delete_with_gallery(record, &user).await {
        Ok(()) => Notice::success("dialog.deletedItems").with("count", 1).flash()?,
        Err(error) => match S::refused_deletion(&error) {
            Some(label) => Notice::error(label).with("record", title).flash()?,
            None => return Err(error),
        },
    }

    Ok(Redirect::back())
}

/// The generic admin form page drawing the section's form declaration, as eraCms PHP `admin/edit.blade.php`.
async fn form_page<S: AdminForm>(record: Option<&S>, request: &Request) -> laravel::Result<Response> {
    let query = list_query(request);
    let user = request.user::<AdminUser>().await?.or_abort(403)?;
    let section = laravel::resolve::<Sections>().await?.find(S::SECTION).or_abort(404)?;
    let create_url = section.create_url(&user)?.map(|url| format!("{url}{query}"));
    let list_url = if section.is_open_to(&user) {
        Some(format!("{}{query}", (section.routes.list_url)()?))
    } else {
        None
    };
    let locale = user.admin_locale();
    let section_title = admin_label(locale, "section", S::SECTION, S::PAGE_TITLE);
    let record_title = record.map_or_else(|| admin_label(locale, "form", "new", "New"), S::title);
    head::merge(Head::new().exact_title(format!("{record_title} · {section_title} · eraCms")));

    let mut fields = S::fields(record, &user).await?;
    let mut values = admin_form::form_values(record).await?;
    let spec = (section.routes.field_spec)();
    spec.apply_locales(&mut fields);
    spec.omit_unreadable(&user, &mut fields, &mut values);
    admin_form::load_maps_key(&mut fields).await?;
    let gallery = match record {
        Some(record) => gallery_tab(section, record.id(), &user).await?,
        None => None,
    };

    Ok(inertia::render(
        "Admin/Edit",
        props! {
            section => S::SECTION,
            title => record.map(|record| record.title().to_owned()),
            fields => admin_form::shown(fields, record.is_some()),
            values,
            gallery,
            locales => website_locales(),
            method => if record.is_some() { "put" } else { "post" },
            action => request.full_url(),
            "listUrl" => list_url,
            "createUrl" => create_url,
            "pageUrl" => record.and_then(S::page_url),
        },
    )
    .into_response())
}

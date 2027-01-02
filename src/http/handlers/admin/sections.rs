//! The shared Create and Edit flow for sections with a form. Each supplies its form declaration and its rules through
//! `AdminForm` and its save through `AdminFormProcessor`, this flow prepares the pages and handles the save.
//!
//! A page's own query string is the list's, carried along to come back to the same page, filters and order.
//!
//! The same addresses serve the modal of the list, which asks for JSON, in the sections whose `forms` open one.

use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::http::Response;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::routing::Bound;
use laravel::validation::ValidRequest;

use super::{Notice, admin_label, list_query, website_locales};
use crate::admin_form::{self, AdminForm, AdminFormProcessor, ModalForm, delete_with_gallery, gallery_tab};
use crate::admin_list::{AdminList, COPY_SOURCE, FormView, FormViews, ListSection, SectionAccess, Sections};
use crate::models::AdminUser;

/// The record a Copy starts from, as `COPY_SOURCE` names it.
#[laravel::query]
pub struct CopyQuery {
    copy_from: Option<String>,
}

/// What a form opens.
enum Opened<'a, S> {
    New,
    /// A new record that starts from the values of another one.
    Copy(&'a S),
    Edit(&'a S),
}

impl<S> Opened<'_, S> {
    fn record(&self) -> Option<&S> {
        match self {
            Self::Edit(record) => Some(record),
            Self::New | Self::Copy(_) => None,
        }
    }

    fn view(&self, forms: FormViews) -> Option<FormView> {
        match self {
            Self::New => Some(forms.create),
            Self::Copy(_) => forms.copy,
            Self::Edit(_) => Some(forms.edit),
        }
    }
}

/// Whether `request` comes from the modal of the list: a visit to the same address gets the page or a redirect.
fn answers_modal(view: Option<FormView>, request: &Request) -> bool {
    view == Some(FormView::Modal) && request.wants_json()
}

pub async fn create<S: AdminForm>(
    registry: Inject<Sections>,
    Authenticated(user): Authenticated<AdminUser>,
    Query(query): Query<CopyQuery>,
    request: Request,
) -> laravel::Result<Response> {
    let section = registry.find(S::SECTION).or_abort(404)?;
    let Some(source) = query.copy_from else {
        return form_page::<S>(section, &user, Opened::New, &request).await;
    };

    section.authorize(&user, SectionAccess::Copy, None)?;
    let id = source.parse().ok().or_abort(404)?;
    S::authorize_targets(&user, &[id]).await?;
    let source = S::find_with_title(id).await?;
    form_page(section, &user, Opened::Copy(&source), &request).await
}

pub async fn store<S: AdminFormProcessor>(
    registry: Inject<Sections>,
    Authenticated(user): Authenticated<AdminUser>,
    input: ValidRequest<S::Input>,
) -> laravel::Result<Response> {
    let (input, request) = input.into_parts();
    let section = registry.find(S::SECTION).or_abort(404)?;

    let record = S::create_record(input, &user).await?;

    let record = S::find_with_title(record.id()).await?;
    let notice = Notice::success("message.itemCreated").with("record", record.title());
    let forms = section.actions.forms;
    if answers_modal(Some(forms.create), &request) || answers_modal(forms.copy, &request) {
        return Ok(Json(notice).into_response());
    }

    notice.flash()?;
    let target = match section.edit_url(&user, record.id())? {
        Some(url) => url,
        None => (section.routes.list_url)()?,
    };
    Ok(Redirect::to(format!("{target}{}", list_query(&request))).into_response())
}

pub async fn edit<S: AdminForm>(
    registry: Inject<Sections>,
    Authenticated(user): Authenticated<AdminUser>,
    record: Bound<S>,
    request: Request,
) -> laravel::Result<Response> {
    let section = registry.find(S::SECTION).or_abort(404)?;
    S::authorize_targets(&user, &[record.id()]).await?;
    let record = S::find_with_title(record.id()).await?;
    form_page(section, &user, Opened::Edit(&record), &request).await
}

/// Saves and stays on the edit page, keeping the list's query string it carries.
pub async fn update<S: AdminFormProcessor>(
    registry: Inject<Sections>,
    Authenticated(user): Authenticated<AdminUser>,
    Bound(record): Bound<S>,
    input: ValidRequest<S::Input>,
) -> laravel::Result<Response> {
    let (input, request) = input.into_parts();
    let section = registry.find(S::SECTION).or_abort(404)?;
    S::authorize_targets(&user, &[record.id()]).await?;
    record.update_from_request(input, &user, &request).await?;

    let notice = Notice::success("message.dataUpdated");
    if answers_modal(Some(section.actions.forms.edit), &request) {
        return Ok(Json(notice).into_response());
    }

    notice.flash()?;
    Ok(Redirect::to(request.full_url()).into_response())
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

/// The section's form declaration with its values, for the modal that asked for it or as the generic admin form page.
async fn form_page<S: AdminForm>(
    section: &'static ListSection,
    user: &AdminUser,
    opened: Opened<'_, S>,
    request: &Request,
) -> laravel::Result<Response> {
    let record = opened.record();
    let mut fields = S::fields(record, user).await?;
    let mut values = admin_form::form_values(record).await?;
    let spec = (section.routes.field_spec)();
    spec.apply_locales(&mut fields);
    spec.omit_unreadable(user, &mut fields, &mut values);
    admin_form::load_maps_key(&mut fields).await?;
    let fields = admin_form::shown(fields, record.is_some());
    if let Opened::Copy(source) = opened {
        admin_form::copy_values(source, &fields, user, &mut values).await?;
    }

    if answers_modal(opened.view(section.actions.forms), request) {
        let form = ModalForm {
            fields,
            values,
            locales: website_locales(),
        };
        // The page has the same address: a stored answer could come back in its place.
        return Ok(Json(form).with_header("cache-control", "no-store"));
    }

    let action = match opened {
        Opened::Copy(_) => request.full_url_without_query([COPY_SOURCE]),
        Opened::New | Opened::Edit(_) => request.full_url(),
    };
    let query = action.find('?').map_or("", |start| &action[start..]);
    let create_url = section.create_url(user)?.map(|url| format!("{url}{query}"));
    let list_url = if section.is_open_to(user) {
        Some(format!("{}{query}", (section.routes.list_url)()?))
    } else {
        None
    };
    let locale = user.admin_locale();
    let section_title = admin_label(locale, "section", S::SECTION, S::PAGE_TITLE);
    let record_title = record.map_or_else(|| admin_label(locale, "form", "new", "New"), S::title);
    head::merge(Head::new().exact_title(format!("{record_title} · {section_title} · eraCms")));
    let gallery = match record {
        Some(record) => gallery_tab(section, record.id(), user).await?,
        None => None,
    };
    let warnings = match record {
        Some(record) => record.warnings().await?,
        None => Vec::new(),
    };

    Ok(inertia::render(
        "Admin/Edit",
        props! {
            section => S::SECTION,
            title => record.map(|record| record.title().to_owned()),
            fields,
            values,
            gallery,
            locales => website_locales(),
            method => if record.is_some() { "put" } else { "post" },
            action,
            "listUrl" => list_url,
            "createUrl" => create_url,
            "pageUrl" => match record {
                Some(record) => record.page_url().await?,
                None => None,
            },
            warnings,
        },
    )
    .into_response())
}

use laravel::http::{Next, Response, middleware};
use laravel::prelude::*;

use super::write_routes;
use crate::admin_form::{AdminForm, form_values};
use crate::admin_list::{AdminList, ListSection};
use crate::http::handlers::admin::{list_changes, list_selections, lists, sections};
use crate::http::middleware::{SectionAccess, require_section_role};
use crate::models::AdminUser;
use laravel::auth::Authenticated;
use serde_json::Value;

pub(crate) fn register_list_routes<S: AdminList>(route: &mut Router, section: &'static ListSection) {
    let list = format!("/list/{}", S::SECTION);
    let record = format!("{list}/{{{}}}", S::PARAMETER);
    let access = |action| require_section_role(section, action);

    route
        .get(&list, lists::index::<S>)
        .middleware(access(SectionAccess::List));
    write_routes(route).group(|route| {
        route
            .patch(&record, list_changes::update::<S>)
            .middleware(access(SectionAccess::ListEdit));
        route
            .delete(&record, sections::destroy::<S>)
            .middleware(access(SectionAccess::Delete));
        route
            .delete(&list, list_selections::destroy::<S>)
            .middleware(access(SectionAccess::DeleteSelection));
    });
}

pub(crate) fn register_form_routes<S: AdminList + AdminForm>(route: &mut Router, section: &'static ListSection) {
    register_list_routes::<S>(route, section);
    let create = format!("/create/{}", S::SECTION);
    let edit = format!("/edit/{}/{{{}}}", S::SECTION, S::PARAMETER);
    let access = |action| require_section_role(section, action);

    route
        .get(&create, sections::create::<S>)
        .middleware(access(SectionAccess::Create));
    route
        .get(&edit, sections::edit::<S>)
        .middleware(access(SectionAccess::Edit));
    write_routes(route).group(|route| {
        route
            .post(&create, sections::store::<S>)
            .middleware((access(SectionAccess::Store), prepare_form(section, stored_values::<S>)));
        route
            .put(&edit, sections::update::<S>)
            .middleware((access(SectionAccess::Edit), prepare_form(section, stored_values::<S>)));
    });
}

type StoredValues = fn(u64) -> std::pin::Pin<Box<dyn Future<Output = laravel::Result<Value>> + Send>>;

fn stored_values<S: AdminForm>(id: u64) -> std::pin::Pin<Box<dyn Future<Output = laravel::Result<Value>> + Send>> {
    Box::pin(async move {
        let record = S::find_with_title(id).await?;
        form_values(Some(&record)).await
    })
}

#[middleware]
async fn prepare_form(
    Authenticated(actor): Authenticated<AdminUser>,
    mut request: Request,
    next: Next,
    section: &'static ListSection,
    stored: StoredValues,
) -> laravel::Result<Response> {
    let spec = (section.routes.field_spec)();
    spec.prepare_form(&mut request);
    let protected = spec.protected_translations(&actor);
    if !protected.is_empty() {
        let values = match request.route(section.routes.parameter) {
            Some(id) => stored(id.parse().ok().or_abort(404)?).await?,
            None => Value::Null,
        };
        request.transform_input(move |input| {
            for &key in &protected {
                restore(input, key, &values);
                if let Some(panel) = input.get_mut("secondary").and_then(Value::as_object_mut) {
                    restore(panel, key, &values["secondary"]);
                }
            }
        });
    }
    Ok(next.run(request).await)
}

// The typed translation write replaces the whole row, so a protected key goes back in with its stored value rather
// than being dropped: dropped, it would be cleared, and a Secondary Locale panel left with only protected values would
// count as blank and remove the translation.
fn restore(input: &mut serde_json::Map<String, Value>, key: &str, stored: &Value) {
    match stored.get(key) {
        Some(value) => {
            input.insert(key.into(), value.clone());
        }
        None => {
            input.remove(key);
        }
    }
}

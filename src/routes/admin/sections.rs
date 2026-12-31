use laravel::http::{Next, Response, middleware};
use laravel::prelude::*;

use super::write_routes;
use crate::admin_form::{AdminForm, AdminFormProcessor};
use crate::admin_list::{AdminList, ListSection, SectionAccess};
use crate::field_spec::FieldSpec;
use crate::http::handlers::admin::{
    gallery_media, gallery_media_forms, gallery_orders, list_changes, list_exports, list_selections, lists, sections,
};
use crate::http::middleware::require_section_role;
use crate::models::{AdminUser, Media};
use laravel::auth::Authenticated;

pub(crate) fn register_list_routes<S: AdminList>(route: &mut Router, section: &'static ListSection) {
    let list = format!("/list/{}", S::SECTION);
    let record = format!("{list}/{{{}}}", S::PARAMETER);
    let access = |action| require_section_role(section, action);

    route
        .get(&list, lists::index::<S>)
        .middleware(access(SectionAccess::List));
    route
        .get(
            &format!("/exportlist/{}/{{format}}", S::SECTION),
            list_exports::show::<S>,
        )
        .middleware(access(SectionAccess::Export));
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

pub(crate) fn register_form_routes<S: AdminList + AdminFormProcessor>(
    route: &mut Router,
    section: &'static ListSection,
) {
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
    if section.actions.media_tab.is_shown() {
        register_gallery_routes::<S>(route, section);
    }
    write_routes(route).group(|route| {
        route
            .post(&create, sections::store::<S>)
            .middleware((access(SectionAccess::Store), prepare_form(section.routes.field_spec)));
        route
            .put(&edit, sections::update::<S>)
            .middleware((access(SectionAccess::Edit), prepare_form(section.routes.field_spec)));
    });
}

/// Whoever can edit the record manages its galleries.
fn register_gallery_routes<S: AdminForm>(route: &mut Router, section: &'static ListSection) {
    let gallery = format!("/edit/{}/{{{}}}/gallery", S::SECTION, S::PARAMETER);
    let item = format!("{gallery}/{{media}}");
    let order = format!("{gallery}/order/{{collection}}");

    route
        .middleware(require_section_role(section, SectionAccess::Edit))
        .group(|route| {
            route.get(&item, gallery_media_forms::edit::<S>);
            write_routes(route).group(|route| {
                route.post(&gallery, gallery_media::store::<S>);
                route.patch(&item, gallery_media::update::<S>);
                route.delete(&item, gallery_media::destroy::<S>);
                route
                    .put(&item, gallery_media_forms::update::<S>)
                    .middleware(prepare_form(Media::field_spec));
                route.put(&order, gallery_orders::update::<S>);
            });
        });
}

#[middleware]
async fn prepare_form(
    Authenticated(actor): Authenticated<AdminUser>,
    mut request: Request,
    next: Next,
    field_spec: fn() -> FieldSpec,
) -> laravel::Result<Response> {
    let spec = field_spec();
    spec.prepare_form(&mut request);
    spec.drop_protected(&actor, &mut request);
    Ok(next.run(request).await)
}

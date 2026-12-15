use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::RouteGroup;

use crate::admin_form::AdminForm;
use crate::admin_list::{AdminList, ListSection, Sections};
use crate::config::admin_path::Prefix;
use crate::http::guards::AdminSession;
use crate::http::handlers::admin::{
    dashboard, list_changes, list_selections, list_suggestions, lists, media, placeholder_content, sections, sessions,
};
use crate::http::middleware::{
    SectionAccess, authenticate_admin, redirect_authenticated_admin, require_csrf_token, require_list_access,
    require_section_role,
};

pub(crate) fn routes(route: &mut Router, prefix: &Prefix, registry: Sections) {
    route.prefix(&format!("/{prefix}")).group(|route| {
        route.middleware(redirect_authenticated_admin).group(|route| {
            route.get("/login", sessions::create);
            route.post("/login", sessions::store);
        });

        route
            .middleware((authenticate_admin, Authenticate::via::<AdminSession>()))
            .group(|route| {
                route.get("/", dashboard::show);
                for section in registry.0 {
                    (section.routes.register)(route, section);
                }
                route
                    .get("/list/{section}/suggest/{field}", list_suggestions::index)
                    .middleware(require_list_access);
                write_routes(route).group(|route| {
                    route.post("/list/articles/placeholder-content", placeholder_content::store);
                    route.post("/logout", sessions::destroy);
                    route.post("/media/{section}/{field}", media::store);
                });
            });
    });
}

fn write_routes(route: &mut Router) -> RouteGroup<'_> {
    route
        .without_middleware::<PreventRequestForgery>()
        .middleware(require_csrf_token)
}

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
            .middleware(access(SectionAccess::Store));
        route
            .put(&edit, sections::update::<S>)
            .middleware(access(SectionAccess::Edit));
    });
}

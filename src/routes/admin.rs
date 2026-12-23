pub(crate) mod sections;

use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::RouteGroup;

use crate::admin_list::Sections;
use crate::config::admin_path::Prefix;
use crate::http::guards::AdminSession;
use crate::http::handlers::admin::{
    dashboard, impersonations, list_suggestions, media, password_reset_links, password_resets, placeholder_content,
    sessions,
};
use crate::http::middleware::{
    authenticate_admin, redirect_authenticated_admin, require_csrf_token, require_list_access, reset_locale,
};

pub(crate) fn routes(route: &mut Router, prefix: &Prefix, registry: Sections) {
    route.prefix(&format!("/{prefix}")).group(|route| {
        route.middleware(redirect_authenticated_admin).group(|route| {
            route.get("/login", sessions::create);
            route.post("/login", sessions::store);
            route.middleware(reset_locale).group(|route| {
                route.get("/password/reset", password_reset_links::create);
                route.get("/password/reset/{token}", password_resets::edit);
                write_routes(route).group(|route| {
                    route.post("/password/email", password_reset_links::store);
                    route.post("/password/reset", password_resets::update);
                });
            });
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
                    route.post("/impersonate/adminusers/{admin_user}", impersonations::store);
                    route.post("/impersonate/stop", impersonations::destroy);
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

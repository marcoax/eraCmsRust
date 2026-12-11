use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::config::admin_path::Prefix;
use crate::http::guards::AdminSession;
use crate::http::handlers::admin::{dashboard, list_changes, list_selections, lists, media, sections, sessions};
use crate::http::middleware::{authenticate_admin, redirect_authenticated_admin, require_csrf_token};
use crate::models::{Article, Example};

pub(crate) fn routes(route: &mut Router, prefix: &Prefix) {
    route.prefix(&format!("/{prefix}")).group(|route| {
        route.middleware(redirect_authenticated_admin).group(|route| {
            route.get("/login", sessions::create);
            route.post("/login", sessions::store);
        });

        route
            .middleware((authenticate_admin, Authenticate::via::<AdminSession>()))
            .group(|route| {
                route.get("/", dashboard::show);

                route.get("/list/examples", lists::index::<Example>);
                route.get("/create/examples", sections::create::<Example>);
                route.get("/edit/examples/{example}", sections::edit::<Example>);
                route.get("/list/articles", lists::index::<Article>);
                route.get("/create/articles", sections::create::<Article>);
                route.get("/edit/articles/{article}", sections::edit::<Article>);
                route
                    .without_middleware::<PreventRequestForgery>()
                    .middleware(require_csrf_token)
                    .group(|route| {
                        route.post("/create/examples", sections::store::<Example>);
                        route.put("/edit/examples/{example}", sections::update::<Example>);
                        route.delete("/list/examples", list_selections::destroy::<Example>);
                        route.patch("/list/examples/{example}", list_changes::update::<Example>);
                        route.delete("/list/examples/{example}", sections::destroy::<Example>);
                        route.post("/logout", sessions::destroy);
                        route.delete("/list/articles", list_selections::destroy::<Article>);
                        route.patch("/list/articles/{article}", list_changes::update::<Article>);
                        route.delete("/list/articles/{article}", sections::destroy::<Article>);
                        route.post("/create/articles", sections::store::<Article>);
                        route.put("/edit/articles/{article}", sections::update::<Article>);
                        route.post("/media/{section}/{field}", media::store);
                    });
            });
    });
}

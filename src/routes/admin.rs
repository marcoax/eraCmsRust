use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::config::admin_path::Prefix;
use crate::http::guards::AdminSession;
use crate::http::handlers::admin::{
    article_list_changes, article_selections, articles, dashboard, examples, media, sessions,
};
use crate::http::middleware::{authenticate_admin, redirect_authenticated_admin, require_csrf_token};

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

                route.get("/list/examples", examples::index);
                route.get("/create/examples", examples::create);
                route.get("/edit/examples/{example}", examples::edit);
                route.get("/list/articles", articles::index);
                route.get("/create/articles", articles::create);
                route.get("/edit/articles/{article}", articles::edit);
                route
                    .without_middleware::<PreventRequestForgery>()
                    .middleware(require_csrf_token)
                    .group(|route| {
                        route.post("/create/examples", examples::store);
                        route.put("/edit/examples/{example}", examples::update);
                        route.delete("/list/examples/{example}", examples::destroy);
                        route.post("/logout", sessions::destroy);
                        route.delete("/list/articles", article_selections::destroy);
                        route.patch("/list/articles/{article}", article_list_changes::update);
                        route.delete("/list/articles/{article}", articles::destroy);
                        route.post("/create/articles", articles::store);
                        route.put("/edit/articles/{article}", articles::update);
                        route.post("/media/{section}/{field}", media::store);
                    });
            });
    });
}

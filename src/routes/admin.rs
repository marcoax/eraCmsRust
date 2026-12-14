use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::admin_list::AdminList;
use crate::config::admin_path::Prefix;
use crate::http::guards::AdminSession;
use crate::http::handlers::admin::{
    dashboard, list_changes, list_selections, list_suggestions, lists, media, placeholder_content, sections, sessions,
};
use crate::http::middleware::{
    SectionAccess, authenticate_admin, redirect_authenticated_admin, require_csrf_token, require_section_role,
};
use crate::models::{Article, Domain, Example, Role, Setting};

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
                route
                    .get("/list/roles", lists::index::<Role>)
                    .middleware(require_section_role(Role::LIST, SectionAccess::List));

                route
                    .get("/create/roles", sections::create::<Role>)
                    .middleware(require_section_role(Role::LIST, SectionAccess::Create));
                route
                    .get("/edit/roles/{role}", sections::edit::<Role>)
                    .middleware(require_section_role(Role::LIST, SectionAccess::Edit));

                route
                    .get("/list/domains", lists::index::<Domain>)
                    .middleware(require_section_role(Domain::LIST, SectionAccess::List));
                route
                    .get("/create/domains", sections::create::<Domain>)
                    .middleware(require_section_role(Domain::LIST, SectionAccess::Create));
                route
                    .get("/edit/domains/{domain}", sections::edit::<Domain>)
                    .middleware(require_section_role(Domain::LIST, SectionAccess::Edit));
                route
                    .get("/list/settings", lists::index::<Setting>)
                    .middleware(require_section_role(Setting::LIST, SectionAccess::List));

                route
                    .get("/create/settings", sections::create::<Setting>)
                    .middleware(require_section_role(Setting::LIST, SectionAccess::Create));
                route
                    .get("/edit/settings/{setting}", sections::edit::<Setting>)
                    .middleware(require_section_role(Setting::LIST, SectionAccess::Edit));

                route
                    .get("/list/examples", lists::index::<Example>)
                    .middleware(require_section_role(Example::LIST, SectionAccess::List));
                route
                    .get("/list/examples/suggest/{field}", list_suggestions::index::<Example>)
                    .middleware(require_section_role(Example::LIST, SectionAccess::List));
                route
                    .get("/create/examples", sections::create::<Example>)
                    .middleware(require_section_role(Example::LIST, SectionAccess::Create));
                route
                    .get("/edit/examples/{example}", sections::edit::<Example>)
                    .middleware(require_section_role(Example::LIST, SectionAccess::Edit));
                route
                    .get("/list/articles", lists::index::<Article>)
                    .middleware(require_section_role(Article::LIST, SectionAccess::List));
                route
                    .get("/create/articles", sections::create::<Article>)
                    .middleware(require_section_role(Article::LIST, SectionAccess::Create));
                route
                    .get("/edit/articles/{article}", sections::edit::<Article>)
                    .middleware(require_section_role(Article::LIST, SectionAccess::Edit));
                route
                    .without_middleware::<PreventRequestForgery>()
                    .middleware(require_csrf_token)
                    .group(|route| {
                        route
                            .delete("/list/roles", list_selections::destroy::<Role>)
                            .middleware(require_section_role(Role::LIST, SectionAccess::Delete));
                        route
                            .delete("/list/roles/{role}", sections::destroy::<Role>)
                            .middleware(require_section_role(Role::LIST, SectionAccess::Delete));
                        route
                            .patch("/list/roles/{role}", list_changes::update::<Role>)
                            .middleware(require_section_role(Role::LIST, SectionAccess::ListEdit));

                        route
                            .delete("/list/settings", list_selections::destroy::<Setting>)
                            .middleware(require_section_role(Setting::LIST, SectionAccess::Delete));
                        route
                            .delete("/list/settings/{setting}", sections::destroy::<Setting>)
                            .middleware(require_section_role(Setting::LIST, SectionAccess::Delete));
                        route
                            .patch("/list/settings/{setting}", list_changes::update::<Setting>)
                            .middleware(require_section_role(Setting::LIST, SectionAccess::ListEdit));
                        route
                            .post("/create/roles", sections::store::<Role>)
                            .middleware(require_section_role(Role::LIST, SectionAccess::Create));
                        route
                            .put("/edit/roles/{role}", sections::update::<Role>)
                            .middleware(require_section_role(Role::LIST, SectionAccess::Edit));
                        route
                            .post("/create/settings", sections::store::<Setting>)
                            .middleware(require_section_role(Setting::LIST, SectionAccess::Edit));
                        route
                            .put("/edit/settings/{setting}", sections::update::<Setting>)
                            .middleware(require_section_role(Setting::LIST, SectionAccess::Edit));

                        route
                            .delete("/list/domains", list_selections::destroy::<Domain>)
                            .middleware(require_section_role(Domain::LIST, SectionAccess::Delete));
                        route
                            .patch("/list/domains/{domain}", list_changes::update::<Domain>)
                            .middleware(require_section_role(Domain::LIST, SectionAccess::ListEdit));
                        route
                            .post("/create/domains", sections::store::<Domain>)
                            .middleware(require_section_role(Domain::LIST, SectionAccess::Edit));
                        route
                            .put("/edit/domains/{domain}", sections::update::<Domain>)
                            .middleware(require_section_role(Domain::LIST, SectionAccess::Edit));
                        route
                            .post("/create/examples", sections::store::<Example>)
                            .middleware(require_section_role(Example::LIST, SectionAccess::Edit));
                        route
                            .put("/edit/examples/{example}", sections::update::<Example>)
                            .middleware(require_section_role(Example::LIST, SectionAccess::Edit));
                        route
                            .delete("/list/examples", list_selections::destroy::<Example>)
                            .middleware(require_section_role(Example::LIST, SectionAccess::Delete));
                        route
                            .patch("/list/examples/{example}", list_changes::update::<Example>)
                            .middleware(require_section_role(Example::LIST, SectionAccess::ListEdit));
                        route
                            .delete("/list/examples/{example}", sections::destroy::<Example>)
                            .middleware(require_section_role(Example::LIST, SectionAccess::Delete));
                        route.post("/list/articles/placeholder-content", placeholder_content::store);
                        route.post("/logout", sessions::destroy);
                        route
                            .delete("/list/articles", list_selections::destroy::<Article>)
                            .middleware(require_section_role(Article::LIST, SectionAccess::Delete));
                        route
                            .patch("/list/articles/{article}", list_changes::update::<Article>)
                            .middleware(require_section_role(Article::LIST, SectionAccess::ListEdit));
                        route
                            .delete("/list/articles/{article}", sections::destroy::<Article>)
                            .middleware(require_section_role(Article::LIST, SectionAccess::Delete));
                        route
                            .post("/create/articles", sections::store::<Article>)
                            .middleware(require_section_role(Article::LIST, SectionAccess::Edit));
                        route
                            .put("/edit/articles/{article}", sections::update::<Article>)
                            .middleware(require_section_role(Article::LIST, SectionAccess::Edit));
                        route.post("/media/{section}/{field}", media::store);
                    });
            });
    });
}

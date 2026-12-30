use laravel::foundation::ApplicationBuilder;
use laravel::head::Head;
use laravel::http::redirect;
use laravel::{Application, inertia, model};

use crate::admin_list::AccessRefused;
use crate::config::admin_path::AdminPath;
use crate::config::password_policy::PasswordPolicy;
use crate::config::trusted_proxies::TrustedProxies;
use crate::config::website_locales::WebsiteLocales;
use crate::http::guards::{AdminSessionEnded, attach_admin_remember_cookie, note_admin_remember_cookie};
use crate::http::handlers::admin::{dashboard, sessions};
use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::languages::active_languages;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    configure_sections(crate::admin_list::Sections(crate::config::admin_list::SECTIONS))
}

pub(crate) fn configure_sections(sections: crate::admin_list::Sections) -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_config(|config, env| {
            config.set(WebsiteLocales::from_env(env, active_languages()));
        })
        .with_services(move |app| {
            // Not in `with_config`, where a test may still replace the active languages.
            app.config().section::<WebsiteLocales>().validate();
            app.instance(sections);
            let password_rule = app.config().section::<PasswordPolicy>().rule();
            app.instance(password_rule);
        })
        .with_routing(move |routing, config| {
            let locales = config.section::<WebsiteLocales>().clone();
            let admin_path = config.section::<AdminPath>().clone();
            routing
                .web(move |route| routes::web::routes(route, &locales, &admin_path, sections))
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        // Let the localized Inertia error page supply its title in SSR and on the client.
        .with_head(|head, _| {
            head.errors(Head::new().exact_title(""));
        })
        // The same answer `authenticate_admin` gives a guest.
        .with_errors(|errors, _| {
            errors.render(|_: &AdminSessionEnded, request, _| {
                (!request.expects_json()).then(|| redirect!(sessions::create))
            });
            errors.render(|refused: &AccessRefused, _, _| {
                matches!(refused, AccessRefused::SectionClosed).then(|| redirect!(dashboard::show))
            });
        })
        .with_middleware(|middleware, config| {
            config.section::<TrustedProxies>().apply(middleware);
            middleware.web(|web| {
                web.prepend(note_admin_remember_cookie)
                    .append(attach_admin_remember_cookie)
                    .append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

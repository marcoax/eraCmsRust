use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::config::admin_path::AdminPath;
use crate::config::website_locales::WebsiteLocales;
use crate::config::website_routes::{CONTACTS, NEWS_LIST};
use crate::http::handlers::{articles, contacts, home, news, news_tags, newsletter_subscriptions};
use crate::http::middleware::{limit_submissions, require_capability, require_csrf_token, set_website_locale};
use crate::routes::admin;

pub(crate) fn routes(
    route: &mut Router,
    locales: &WebsiteLocales,
    admin_path: &AdminPath,
    sections: crate::admin_list::Sections,
) {
    admin::routes(route, &admin_path.prefix, sections);

    if locales.is_multilingual() {
        route.redirect("/", &format!("/{}/", locales.primary));
        for locale in &locales.locales {
            route.get(&format!("/{locale}/"), home::show);
            news_routes(route, locale, &format!("/{locale}"));
            contact_routes(route, locale, &format!("/{locale}"));
            newsletter_routes(route, &format!("/{locale}"));
            route.get(&format!("/{locale}/{{slug}}"), articles::show);
        }
        route.fallback(async || laravel::abort(404));
    } else {
        route.get("/", home::show);
        news_routes(route, &locales.primary, "");
        contact_routes(route, &locales.primary, "");
        newsletter_routes(route, "");
        // As the fallback, the Article lookup comes after the files in `public/`, which share its root.
        route.fallback(articles::show);
    }
}

fn news_routes(route: &mut Router, locale: &str, prefix: &str) {
    let Some(path) = NEWS_LIST.resolve(locale, &[]) else {
        return;
    };
    route.get(&format!("{prefix}/{path}"), news::index);
    route.get(&format!("{prefix}/{path}/tags/{{tag}}"), news_tags::show);
    route.get(&format!("{prefix}/{path}/{{slug}}"), news::show);
}

fn contact_routes(route: &mut Router, locale: &str, prefix: &str) {
    let Some(path) = CONTACTS.resolve(locale, &[]) else {
        return;
    };
    let path = format!("{prefix}/{path}");
    route.get(&path, contacts::show).middleware(set_website_locale);
    route
        .without_middleware::<PreventRequestForgery>()
        .middleware((
            limit_submissions("contact-form", "default", 5),
            require_capability(|capabilities| capabilities.contact_form),
            require_csrf_token,
            set_website_locale,
        ))
        .group(|route| {
            route.post(&path, contacts::store);
        });
}

fn newsletter_routes(route: &mut Router, prefix: &str) {
    let path = format!("{prefix}/{}", newsletter_subscriptions::PATH);
    route
        .without_middleware::<PreventRequestForgery>()
        .middleware((
            limit_submissions("newsletter", "newsletter", 5),
            require_capability(|capabilities| capabilities.newsletter),
            require_csrf_token,
            set_website_locale,
        ))
        .group(|route| {
            route.post(&path, newsletter_subscriptions::store);
        });
}

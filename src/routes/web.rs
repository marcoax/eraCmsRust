use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::config::admin_path::AdminPath;
use crate::config::website_locales::WebsiteLocales;
use crate::config::website_routes::{CONTACTS, NEWS_LIST};
use crate::http::handlers::{articles, contacts, home, news, news_tags, newsletter_subscriptions};
use crate::http::middleware::{limit_submissions, require_capability, require_csrf_token, set_website_locale};
use crate::http::website_page::{self, WebsiteRoutes};
use crate::routes::admin;

pub(crate) fn routes(
    route: &mut Router,
    locales: &WebsiteLocales,
    admin_path: &AdminPath,
    sections: crate::admin_list::Sections,
) {
    admin::routes(route, &admin_path.prefix, sections);

    route
        .middleware(set_website_locale)
        .group(|route| website(route, locales));
}

fn website(route: &mut Router, locales: &WebsiteLocales) {
    if locales.is_multilingual() {
        route.redirect("/", &format!("/{}/", locales.primary));
    }
    for locale in &locales.locales {
        let prefix = if locales.is_multilingual() {
            format!("/{locale}")
        } else {
            String::new()
        };
        let contacts = CONTACTS.resolve(locale, &[]).map(|path| locales.address(locale, &path));
        pages(&mut WebsiteRoutes::new(route), locale, &prefix, contacts.as_deref());
        if let Some(path) = contacts {
            contact_form(route, &path);
        }
        newsletter_routes(route, &prefix);
    }
    let mut pages = WebsiteRoutes::new(route);
    if locales.is_multilingual() {
        pages.fallback(website_page::missing);
    } else {
        // As the fallback, the Article lookup comes after the files in `public/`, which share its root.
        pages.fallback(articles::show);
    }
}

fn pages(route: &mut WebsiteRoutes<'_>, locale: &str, prefix: &str, contacts: Option<&str>) {
    route.get(&format!("{prefix}/"), home::show);
    if let Some(path) = NEWS_LIST.resolve(locale, &[]) {
        route.get(&format!("{prefix}/{path}"), news::index);
        route.get(&format!("{prefix}/{path}/tags/{{tag}}"), news_tags::show);
        route.get(&format!("{prefix}/{path}/{{slug}}"), news::show);
    }
    if let Some(path) = contacts {
        route.get(path, contacts::show);
    }
    if !prefix.is_empty() {
        route.get(&format!("{prefix}/{{slug}}"), articles::show);
    }
}

fn contact_form(route: &mut Router, path: &str) {
    route
        .without_middleware::<PreventRequestForgery>()
        .middleware((
            limit_submissions("contact-form", "default", 5),
            require_capability(|capabilities| capabilities.contact_form),
            require_csrf_token,
        ))
        .group(|route| {
            route.post(path, contacts::store);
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
        ))
        .group(|route| {
            route.post(&path, newsletter_subscriptions::store);
        });
}

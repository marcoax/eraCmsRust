use laravel::head::{self, Head};
use laravel::inertia::{self, Props, RootPage, props};
use laravel::prelude::*;
use laravel::view::Html;

use crate::config::admin_path::AdminPath;
use crate::config::website_locales::WebsiteLocales;
use crate::http::guards::AdminSession;
use crate::http::handlers::{articles, contacts, news, news_tags};
use crate::http::website_footer::WebsiteFooter;
use crate::http::website_menu::{main_menu, menu_type};
use crate::languages::find_language;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let config = laravel::config();
        let locales = config.section::<WebsiteLocales>();
        let (locale, page_path) = locales.for_path(request.path());
        // Admin pages have no localized addresses to point to.
        let is_admin = config.section::<AdminPath>().prefix.contains(request.path());
        // Missing admin routes never reach the authentication middleware.
        let admin_locale = if is_admin {
            let guard = laravel::resolve::<AdminSession>().await?;
            Some(
                guard
                    .admin_user(request)
                    .await?
                    .map_or("en", |user| user.admin_locale()),
            )
        } else {
            None
        };
        // The page of an Article or a News shares the addresses of the same record instead, and Contacts and the News
        // lists their translated ones.
        let website_locales = if locales.is_multilingual()
            && !is_admin
            && !request.route_is(articles::show)
            && !request.route_is(news::show)
            && !request.route_is(news::index)
            && !request.route_is(news_tags::show)
            && !request.route_is(contacts::show)
        {
            let query = request
                .uri()
                .query()
                .map_or_else(String::new, |query| format!("?{query}"));
            let pages = locales
                .locales
                .iter()
                .map(|code| (code.as_str(), format!("/{code}{page_path}{query}")));
            Some(language_links(request, locale, pages))
        } else {
            None
        };

        let layout_locale = (!is_admin).then(|| locale.to_owned());

        Ok(props! {
            name => config.app.name.clone(),
            if let Some(locale) = admin_locale {
                "adminLocale" => inertia::always(locale),
            }
            "websiteLocale" => inertia::always(locale),
            if let Some(links) = website_locales {
                "websiteLocales" => inertia::always(links),
            }
            if let Some(locale) = layout_locale {
                "homeUrl" => locales.address(&locale, ""),
                "menuType" => inertia::lazy(menu_type),
                "mainMenu" => {
                    let locale = locale.clone();
                    inertia::lazy(async move || main_menu(&locale).await)
                },
                "footer" => inertia::lazy(async move || WebsiteFooter::in_locale(&locale).await),
            }
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    /// Admin pages load the admin stylesheet, and website pages the website's: neither reaches the other.
    fn root_view(&self, page: &RootPage<'_>) -> laravel::Result<Html> {
        let view = if page.page().props.contains_key("adminLocale") {
            "admin"
        } else {
            "app"
        };

        page.view(view).render()
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

/// The language selector's links, one per Website Locale that has this page, the other locales' also as head alternates.
pub(crate) fn language_links<'a>(
    request: &Request,
    current: &str,
    pages: impl IntoIterator<Item = (&'a str, String)>,
) -> Vec<serde_json::Value> {
    let origin = request.origin();
    let mut head = Head::new();
    let links = pages
        .into_iter()
        .map(|(code, href)| {
            if code != current {
                head = std::mem::take(&mut head).alternate(code, format!("{origin}{href}"));
            }
            let name = find_language(code).map_or(code, |language| &language.native);
            serde_json::json!({"locale": code, "name": name, "href": href})
        })
        .collect();
    head::merge(head);
    links
}

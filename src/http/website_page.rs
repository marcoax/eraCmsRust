//! Website pages declare the destinations shared by the language selector and the head.

use laravel::head::{self, Head};
use laravel::http::{Next, middleware};
use laravel::inertia::{self, IntoProps};
use laravel::prelude::*;
use laravel::routing::{Handler, Route};
use serde::Serialize;

use crate::config::admin_path::AdminPath;
use crate::config::website_locales::WebsiteLocales;
use crate::config::website_routes::RoutePattern;
use crate::languages::find_language;

/// Only handlers that choose destinations can register a website page.
pub(crate) struct WebsiteRoutes<'a>(&'a mut Router);

impl<'a> WebsiteRoutes<'a> {
    pub(crate) fn new(router: &'a mut Router) -> Self {
        Self(router)
    }

    pub(crate) fn get<F, T: 'static>(&mut self, uri: &str, handler: impl Handler<T> + Fn(Request) -> F) -> &mut Route
    where
        F: Future<Output = laravel::Result<WebsitePage>>,
    {
        self.0.get(uri, handler).middleware(missing_page_links)
    }

    pub(crate) fn fallback<F, T: 'static>(&mut self, handler: impl Handler<T> + Fn(Request) -> F)
    where
        F: Future<Output = laravel::Result<WebsitePage>>,
    {
        self.0.fallback(handler).middleware(missing_page_links);
    }
}

pub(crate) struct WebsitePage(Response);

impl IntoResponse for WebsitePage {
    fn into_response(self) -> Response {
        self.0
    }
}

impl WebsitePage {
    pub(crate) fn render(
        request: &Request,
        destinations: Destinations<'_>,
        allowed_query: &[&str],
        component: &str,
        props: impl IntoProps,
    ) -> Self {
        let mut page = inertia::render(component, props);
        if let Some(links) = destinations.links(request, allowed_query) {
            let origin = request.origin();
            let config = laravel::config();
            let primary = &config.section::<WebsiteLocales>().primary;
            let mut head = Head::new();
            for link in &links {
                let url = format!("{origin}{}", link.href);
                head = head.alternate(&link.locale, &url);
                if &link.locale == primary {
                    head = head.alternate("x-default", url);
                }
            }
            head::merge(head);
            page = page.with("websiteLocales", inertia::always(links));
        }
        Self(page.into_response())
    }

    pub(crate) fn redirect(path: &str) -> Self {
        Self(Redirect::to(path).into_response())
    }
}

pub(crate) enum Destinations<'a> {
    Unchanged,
    Route(RoutePattern, &'a str),
    Record(&'a dyn Fn(&str) -> Option<String>),
    /// The page exists in its own language only: no selector and no alternates.
    #[cfg_attr(not(test), expect(dead_code, reason = "no page needs it yet"))]
    NoAlternatives,
}

#[derive(Serialize)]
struct LanguageLink {
    locale: String,
    name: String,
    href: String,
}

impl Destinations<'_> {
    fn links(&self, request: &Request, allowed_query: &[&str]) -> Option<Vec<LanguageLink>> {
        let config = laravel::config();
        let locales = config.section::<WebsiteLocales>();
        if !locales.is_multilingual() || matches!(self, Self::NoAlternatives) {
            return None;
        }
        let (_, path) = locales.for_path(request.path());
        let query = request
            .uri()
            .query()
            .unwrap_or_default()
            .split('&')
            .filter(|pair| {
                let name = pair.split_once('=').map_or(*pair, |(name, _)| name);
                allowed_query.contains(&name)
            })
            .collect::<Vec<_>>()
            .join("&");
        let mut links = Vec::new();
        for code in &locales.locales {
            let href = match self {
                Self::Unchanged => Some(format!("/{code}{path}")),
                Self::Route(route, suffix) => route
                    .resolve(code, &[])
                    .map(|path| format!("{}{suffix}", locales.address(code, &path))),
                Self::Record(address) => address(code),
                Self::NoAlternatives => None,
            };
            let Some(mut href) = href else { continue };
            if !query.is_empty() {
                href.push('?');
                href.push_str(&query);
            }
            links.push(LanguageLink::new(code, href));
        }
        Some(links)
    }
}

impl LanguageLink {
    fn new(code: &str, href: String) -> Self {
        let name = find_language(code).map_or(code, |language| &language.native);
        Self {
            locale: code.to_owned(),
            name: name.to_owned(),
            href,
        }
    }
}

pub(crate) async fn missing(_request: Request) -> laravel::Result<WebsitePage> {
    Err(laravel::abort(404))
}

#[middleware]
async fn missing_page_links(request: Request, next: Next) -> laravel::Result<Response> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    let is_admin = config.section::<AdminPath>().prefix.contains(request.path());
    let response = next.run(request).await;
    if response.status() == 404 && !is_admin && locales.is_multilingual() {
        let links = locales
            .locales
            .iter()
            .map(|code| LanguageLink::new(code, locales.address(code, "")))
            .collect::<Vec<_>>();
        inertia::share("websiteLocales", inertia::always(links))?;
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use laravel::prelude::*;

    use super::{Destinations, WebsiteLocales};

    #[laravel::test(app = crate::testing::create)]
    async fn a_page_without_alternatives_has_no_language_links(_app: Application) {
        let request = Request::from_http(laravel::axum::http::Request::new(Default::default()));

        assert!(laravel::config().section::<WebsiteLocales>().is_multilingual());
        assert!(Destinations::NoAlternatives.links(&request, &[]).is_none());
    }
}

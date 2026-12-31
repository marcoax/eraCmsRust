//! Website pages declare the destinations shared by the language selector and the head.

use laravel::head::{self, Head};
use laravel::inertia::{self, IntoProps};
use laravel::prelude::*;
use laravel::routing::{Handler, Route};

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
        self.0.get(uri, handler)
    }

    pub(crate) fn fallback<F, T: 'static>(&mut self, handler: impl Handler<T> + Fn(Request) -> F)
    where
        F: Future<Output = laravel::Result<WebsitePage>>,
    {
        self.0.fallback(handler);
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
        destinations: Option<Destinations<'_>>,
        allowed_query: &[&str],
        component: &str,
        props: impl IntoProps,
    ) -> Self {
        let mut page = inertia::render(component, props);
        if let Some(links) = destinations.and_then(|paths| paths.links(request, allowed_query)) {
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
}

impl Destinations<'_> {
    fn links(&self, request: &Request, allowed_query: &[&str]) -> Option<Vec<serde_json::Value>> {
        let config = laravel::config();
        let locales = config.section::<WebsiteLocales>();
        if !locales.is_multilingual() {
            return None;
        }
        let (current, path) = locales.for_path(request.path());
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
        let origin = request.origin();
        let mut head = Head::new();
        let mut links = Vec::new();
        for code in &locales.locales {
            let href = match self {
                Self::Unchanged => Some(format!("/{code}{path}")),
                Self::Route(route, suffix) => route
                    .resolve(code, &[])
                    .map(|path| format!("{}{suffix}", locales.address(code, &path))),
                Self::Record(address) => address(code),
            };
            let Some(mut href) = href else { continue };
            if !query.is_empty() {
                href.push('?');
                href.push_str(&query);
            }
            if code != current {
                head = head.alternate(code, format!("{origin}{href}"));
            }
            let name = find_language(code).map_or(code, |language| &language.native);
            links.push(serde_json::json!({"locale": code, "name": name, "href": href}));
        }
        head::merge(head);
        Some(links)
    }
}

/// An unmatched path has no record to translate. Keep the path on the framework's error page.
pub(crate) async fn missing(request: Request) -> laravel::Result<WebsitePage> {
    if !laravel::config().section::<AdminPath>().prefix.contains(request.path())
        && let Some(links) = Destinations::Unchanged.links(&request, &[])
    {
        inertia::share("websiteLocales", inertia::always(links))?;
    }
    Err(laravel::abort(404))
}

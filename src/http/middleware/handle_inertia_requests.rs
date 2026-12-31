use laravel::inertia::{self, Props, RootPage, props};
use laravel::prelude::*;
use laravel::view::Html;

use crate::config::admin_path::AdminPath;
use crate::config::website_locales::WebsiteLocales;
use crate::http::guards::AdminSession;
use crate::http::website_footer::WebsiteFooter;
use crate::http::website_menu::{main_menu, menu_type};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let config = laravel::config();
        let locales = config.section::<WebsiteLocales>();
        let (locale, _) = locales.for_path(request.path());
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
        let layout_locale = (!is_admin).then(|| locale.to_owned());

        Ok(props! {
            name => config.app.name.clone(),
            if let Some(locale) = admin_locale {
                "adminLocale" => inertia::always(locale),
            }
            "websiteLocale" => inertia::always(locale),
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

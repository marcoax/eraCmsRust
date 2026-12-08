use laravel::prelude::*;

use crate::config::website_locales::WebsiteLocales;
use crate::http::handlers::home;

pub(crate) fn routes(route: &mut Router, locales: &WebsiteLocales) {
    if locales.is_multilingual() {
        route.redirect("/", &format!("/{}/", locales.primary));
        for locale in &locales.locales {
            route.get(&format!("/{locale}/"), home::show);
        }
    } else {
        route.get("/", home::show);
    }

    route.fallback(async || laravel::abort(404));
}

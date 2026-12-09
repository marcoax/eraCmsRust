use laravel::prelude::*;

use crate::config::admin_path::AdminPath;
use crate::config::website_locales::WebsiteLocales;
use crate::http::handlers::home;
use crate::routes::admin;

pub(crate) fn routes(route: &mut Router, locales: &WebsiteLocales, admin_path: &AdminPath) {
    admin::routes(route, &admin_path.prefix);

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

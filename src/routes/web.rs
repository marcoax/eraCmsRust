use laravel::prelude::*;

use crate::config::admin_path::AdminPath;
use crate::config::website_locales::WebsiteLocales;
use crate::http::handlers::{articles, home, news, news_tags};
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
            route.get(&format!("/{locale}/news"), news::index);
            route.get(&format!("/{locale}/news/tags/{{tag}}"), news_tags::show);
            route.get(&format!("/{locale}/news/{{slug}}"), news::show);
            route.get(&format!("/{locale}/{{slug}}"), articles::show);
        }
        route.fallback(async || laravel::abort(404));
    } else {
        route.get("/", home::show);
        route.get("/news", news::index);
        route.get("/news/tags/{tag}", news_tags::show);
        route.get("/news/{slug}", news::show);
        // As the fallback, the Article lookup comes after the files in `public/`, which share its root.
        route.fallback(articles::show);
    }
}

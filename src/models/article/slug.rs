use crate::config::admin_path::{AdminPath, RESERVED_PREFIXES};
use crate::config::website_locales::WebsiteLocales;

/// With a single Website Locale, pages sit at `/{slug}` beside the application's own first path segments, which win.
pub(crate) fn is_reserved_slug(slug: &str) -> bool {
    RESERVED_PREFIXES.contains(&slug) || laravel::config().section::<AdminPath>().prefix.as_str() == slug
}

/// Reserved slugs are refused only at the root of a single-language website: a nested Article may use them.
pub(crate) fn reserved_slug(parent_id: Option<u64>, slug: &str) -> bool {
    parent_id.is_none() && !laravel::config().section::<WebsiteLocales>().is_multilingual() && is_reserved_slug(slug)
}

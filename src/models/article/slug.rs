use crate::config::admin_path::{AdminPath, RESERVED_PREFIXES};

/// With a single Website Locale, pages sit at `/{slug}` beside the application's own first path segments, which win.
pub(crate) fn is_reserved_slug(slug: &str) -> bool {
    RESERVED_PREFIXES.contains(&slug) || laravel::config().section::<AdminPath>().prefix.as_str() == slug
}

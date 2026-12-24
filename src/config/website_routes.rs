//! The public path of each content type in each Website Locale, as eraCms PHP `resources/lang/{locale}/routes.php`.

/// The longest path a `permalink` column holds.
const MAX_LENGTH: usize = 255;

pub(crate) const CONTACTS: RoutePattern = RoutePattern {
    en: "contacts",
    it: "contatti",
};

pub(crate) const NEWS_LIST: RoutePattern = RoutePattern { en: "news", it: "news" };

pub(crate) const NEWS: RoutePattern = RoutePattern {
    en: "news/{news}",
    it: "news/{news}",
};

pub(crate) const NEWS_TAG: RoutePattern = RoutePattern {
    en: "news/tags/{tag}",
    it: "news/tags/{tag}",
};

pub(crate) const PRODUCT: RoutePattern = RoutePattern {
    en: "products/{category}/{product}",
    it: "prodotti/{category}/{product}",
};

pub(crate) const PROJECT: RoutePattern = RoutePattern {
    en: "projects/{project}",
    it: "progetti-di-territorio/{project}",
};

/// A path whose `{name}` segments are filled with slugs, as eraCms PHP `RoutePattern`.
pub(crate) struct RoutePattern {
    en: &'static str,
    it: &'static str,
}

impl RoutePattern {
    /// The path in `locale`, without slashes around it. `None` when the locale has no pattern, a segment has no slug or
    /// the path is longer than a permalink may be: an address with a hole would lead nowhere.
    pub(crate) fn resolve(&self, locale: &str, slugs: &[(&str, &str)]) -> Option<String> {
        let pattern = match locale {
            "en" => self.en,
            "it" => self.it,
            _ => return None,
        };
        let segments: Option<Vec<&str>> = pattern
            .split('/')
            .map(|segment| {
                let Some(name) = segment.strip_prefix('{').and_then(|name| name.strip_suffix('}')) else {
                    return Some(segment);
                };
                slugs
                    .iter()
                    .find(|(slug_name, _)| *slug_name == name)
                    .map(|(_, slug)| *slug)
                    .filter(|slug| is_segment(slug))
            })
            .collect();

        segments
            .map(|segments| segments.join("/"))
            .filter(|path| path.chars().count() <= MAX_LENGTH)
    }
}

/// Whether the slug stands as one path segment: it has the characters the slug fields accept.
fn is_segment(slug: &str) -> bool {
    !slug.is_empty()
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::{PRODUCT, PROJECT};

    #[test]
    fn each_locale_has_its_own_path() {
        let slugs = [("category", "sites"), ("product", "launch")];
        assert_eq!(PRODUCT.resolve("en", &slugs).as_deref(), Some("products/sites/launch"));
        assert_eq!(PRODUCT.resolve("it", &slugs).as_deref(), Some("prodotti/sites/launch"));
        assert_eq!(PRODUCT.resolve("fr", &slugs), None);
    }

    #[test]
    fn a_slug_that_is_missing_or_not_one_segment_gives_no_path() {
        assert_eq!(PRODUCT.resolve("en", &[("product", "launch")]), None);
        for slug in ["", " ", "..", "a/b", "/a", "a?b", "a#b", "{category}", "à"] {
            assert_eq!(PROJECT.resolve("en", &[("project", slug)]), None, "{slug:?}");
        }
    }

    #[test]
    fn a_path_longer_than_a_permalink_is_refused() {
        let prefix = "projects/".len();
        let longest = "a".repeat(255 - prefix);
        assert_eq!(
            PROJECT.resolve("en", &[("project", &longest)]).map(|path| path.len()),
            Some(255)
        );
        assert_eq!(PROJECT.resolve("en", &[("project", &format!("{longest}a"))]), None);
    }
}

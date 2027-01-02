//! The public path of each content type in each Website Locale, translated in `resources/js/i18n/<code>/routes.json`.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::languages::catalog_translation;

/// Each catalog as its language code and its JSON, written by `build.rs`.
const CATALOGS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/route_catalogs.rs"));

type Paths = HashMap<&'static str, HashMap<String, String>>;

static PATHS: LazyLock<Paths> = LazyLock::new(|| paths_of(CATALOGS));

fn paths_of(catalogs: &[(&'static str, &str)]) -> Paths {
    catalogs
        .iter()
        .map(|(code, catalog)| (*code, serde_json::from_str(catalog).expect("a valid route catalog")))
        .collect()
}

/// The longest path a `permalink` column holds.
const MAX_LENGTH: usize = 255;

pub(crate) const CONTACTS: RoutePattern = RoutePattern::new("contacts", "");
pub(crate) const NEWS_LIST: RoutePattern = RoutePattern::new("news", "");
pub(crate) const NEWS: RoutePattern = RoutePattern::new("news", "/{news}");
pub(crate) const NEWS_TAG: RoutePattern = RoutePattern::new("news", "/tags/{tag}");
pub(crate) const PRODUCT: RoutePattern = RoutePattern::new("products", "");
pub(crate) const PROJECT: RoutePattern = RoutePattern::new("projects", "");

/// A translated path, followed by what every language shares. Its `{name}` segments are filled with slugs.
pub(crate) struct RoutePattern {
    key: &'static str,
    tail: &'static str,
}

impl RoutePattern {
    const fn new(key: &'static str, tail: &'static str) -> Self {
        Self { key, tail }
    }

    /// Whether `segments` is one path this route handles in `locale`: its placeholders match one segment each.
    pub(crate) fn matches(&self, locale: &str, segments: &[&str]) -> bool {
        let Some(translated) = translated_path(&PATHS, locale, self.key) else {
            return false;
        };
        let pattern = if self.tail.is_empty() {
            translated.to_owned()
        } else {
            format!("{translated}{}", self.tail)
        };
        let expected: Vec<&str> = pattern.split('/').collect();
        expected.len() == segments.len()
            && expected.iter().zip(segments).all(|(expected, segment)| {
                if expected.starts_with('{') && expected.ends_with('}') {
                    !segment.is_empty() && !segment.contains('/')
                } else {
                    expected == segment
                }
            })
    }

    /// The path in `locale`, without slashes around it, in English where `locale` does not translate it. `None` when a
    /// segment has no slug or the path is longer than a permalink may be: an address with a hole would lead nowhere.
    pub(crate) fn resolve(&self, locale: &str, slugs: &[(&str, &str)]) -> Option<String> {
        let translated = translated_path(&PATHS, locale, self.key)?;
        let pattern = format!("{translated}{}", self.tail);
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

fn translated_path<'a>(paths: &'a Paths, locale: &str, key: &str) -> Option<&'a str> {
    catalog_translation(locale, |code| paths.get(code)?.get(key).map(String::as_str))
}

/// Whether an Article's path is one an explicit application route handles, other than the Article standing for the
/// News or Contacts pages.
pub(crate) fn hidden_by_application_route(locale: &str, relative: &str) -> bool {
    let segments: Vec<&str> = relative.split('/').collect();
    if CONTACTS.matches(locale, &segments) || NEWS_LIST.matches(locale, &segments) {
        return false;
    }

    NEWS.matches(locale, &segments) || NEWS_TAG.matches(locale, &segments)
}

/// Whether the slug stands as one path segment: it has the characters the slug fields accept.
pub(crate) fn is_segment(slug: &str) -> bool {
    !slug.is_empty()
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::{CONTACTS, PATHS, PRODUCT, PROJECT, is_segment, paths_of, translated_path};
    use crate::config::admin_path::RESERVED_PREFIXES;

    #[test]
    fn each_locale_has_its_own_path_and_english_fills_the_rest() {
        let slugs = [("category", "sites"), ("product", "launch")];
        for (locale, expected) in [
            ("en", "products/sites/launch"),
            ("it", "prodotti/sites/launch"),
            ("ia", "products/sites/launch"),
        ] {
            assert_eq!(PRODUCT.resolve(locale, &slugs).as_deref(), Some(expected));
        }
        assert_eq!(CONTACTS.resolve("it", &[]).as_deref(), Some("contatti"));
    }

    #[test]
    fn a_missing_or_blank_path_is_the_english_one() {
        let paths = paths_of(&[
            (
                "en",
                r#"{"contacts":"contacts","news":"news","products":"products","projects":"projects"}"#,
            ),
            ("it", r#"{"contacts":"","news":" \t","projects":"progetti"}"#),
        ]);
        for (key, expected) in [
            ("contacts", "contacts"),
            ("news", "news"),
            ("products", "products"),
            ("projects", "progetti"),
        ] {
            assert_eq!(translated_path(&paths, "it", key), Some(expected), "{key}");
        }
    }

    /// A translated path is part of a public address: no empty, encoded or reserved segment may reach it.
    #[test]
    fn every_translated_path_is_a_safe_address() {
        for (code, paths) in PATHS.iter() {
            for key in paths.keys() {
                let placeholders: &[&str] = match key.as_str() {
                    "contacts" | "news" => &[],
                    "products" => &["{category}", "{product}"],
                    "projects" => &["{project}"],
                    _ => panic!("{code}: unknown path `{key}`"),
                };
                let path = translated_path(&PATHS, code, key).expect("a translated path or an English fallback");
                let segments: Vec<&str> = path.split('/').collect();
                let (first, rest) = segments.split_first().expect("split gives a segment");
                assert!(
                    is_segment(first) && !RESERVED_PREFIXES.contains(first),
                    "{code} {key}: {path}"
                );
                assert_eq!(rest, placeholders, "{code} {key}: {path}");
            }
        }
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

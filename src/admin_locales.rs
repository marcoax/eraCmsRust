//! The Admin Locales: the languages of `resources/languages.json` that have an admin Label catalog.

use std::sync::LazyLock;

use serde::Deserialize;
use serde_json::Value;

/// Each catalog as its language code and its JSON, written by `build.rs`.
const CATALOGS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/admin_catalogs.rs"));

#[derive(Deserialize)]
struct Language {
    code: String,
    native: String,
}

pub struct AdminLocale {
    pub code: String,
    /// The native name, capitalized to stand alone in a select.
    pub name: String,
    catalog: Value,
}

static ADMIN_LOCALES: LazyLock<Vec<AdminLocale>> = LazyLock::new(|| {
    let languages: Vec<Language> =
        serde_json::from_str(include_str!("../resources/languages.json")).expect("a valid list of languages");

    languages
        .into_iter()
        .filter_map(|Language { code, native }| {
            let (_, catalog) = CATALOGS.iter().find(|(catalog_code, _)| *catalog_code == code)?;
            let mut letters = native.chars();
            let name = letters.next()?.to_uppercase().chain(letters).collect();
            let catalog = serde_json::from_str(catalog).expect("a valid admin Label catalog");
            Some(AdminLocale { code, name, catalog })
        })
        .collect()
});

/// In the order of the list of languages.
pub fn admin_locales() -> &'static [AdminLocale] {
    &ADMIN_LOCALES
}

pub fn find_admin_locale(code: &str) -> Option<&'static AdminLocale> {
    admin_locales().iter().find(|locale| locale.code == code)
}

/// The Label `<group>.<key>` in `locale`, else in English: for what the server writes itself, such as page titles.
pub fn admin_label<'a>(locale: &str, group: &str, key: &str, fallback: &'a str) -> &'a str {
    [locale, "en"]
        .into_iter()
        .find_map(|code| find_admin_locale(code)?.catalog[group][key].as_str())
        .unwrap_or(fallback)
}

/// The Admin Locale an `Accept-Language` header asks for first, English when it asks for none. A region is optional on
/// either side: `it-CH` reads `it`, and `pt` reads `pt-BR`.
pub fn preferred_admin_locale(accept_language: &str) -> &'static str {
    let mut tags: Vec<(&str, f32)> = accept_language
        .split(',')
        .filter_map(|item| {
            let mut parts = item.split(';');
            let tag = parts.next()?.trim();
            let quality = parts
                .find_map(|part| part.trim().strip_prefix("q="))
                .and_then(|quality| quality.parse().ok())
                .unwrap_or(1.0);
            (quality > 0.0).then_some((tag, quality))
        })
        .collect();
    tags.sort_by(|a, b| b.1.total_cmp(&a.1));

    let language = |tag: &str| tag.split('-').next().unwrap_or_default().to_ascii_lowercase();
    tags.iter()
        .find_map(|(tag, _)| {
            admin_locales()
                .iter()
                .find(|locale| locale.code.eq_ignore_ascii_case(tag))
                .or_else(|| {
                    admin_locales()
                        .iter()
                        .find(|locale| language(&locale.code) == language(tag))
                })
        })
        .map_or("en", |locale| &locale.code)
}

#[cfg(test)]
mod tests {
    use super::preferred_admin_locale;

    #[test]
    fn the_most_preferred_admin_locale_of_the_header_wins() {
        for (header, expected) in [
            ("", "en"),
            ("it", "it"),
            ("IT-ch,en;q=0.8", "it"),
            ("en;q=0.5, it;q=0.9", "it"),
            ("it;q=0, en", "en"),
            ("xx, it;q=0.2", "it"),
            ("xx", "en"),
        ] {
            assert_eq!(preferred_admin_locale(header), expected, "{header}");
        }
    }
}

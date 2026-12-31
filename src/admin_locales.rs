//! The Admin Locales: the two-letter codes in `resources/languages.json` that have an admin Label catalog.

use std::sync::LazyLock;

use serde_json::Value;

use crate::languages::{Language, catalog_translation, languages};

/// Each catalog as its language code and its JSON, written by `build.rs`.
const CATALOGS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/admin_catalogs.rs"));

pub struct AdminLocale {
    pub code: String,
    /// The native name, capitalized to stand alone in a select.
    pub name: String,
    catalog: Value,
}

static ADMIN_LOCALES: LazyLock<Vec<AdminLocale>> = LazyLock::new(|| locales_with_catalogs(languages(), CATALOGS));

fn locales_with_catalogs(languages: &[Language], catalogs: &[(&str, &str)]) -> Vec<AdminLocale> {
    languages
        .iter()
        .filter(|language| language.code.len() == 2 && language.code.bytes().all(|c| c.is_ascii_lowercase()))
        .filter_map(|language| {
            let (_, catalog) = catalogs.iter().find(|(code, _)| *code == language.code)?;
            let catalog = serde_json::from_str(catalog).expect("a valid admin Label catalog");
            Some(AdminLocale {
                code: language.code.clone(),
                name: language.title(),
                catalog,
            })
        })
        .collect()
}

/// In the order of the list of languages.
pub fn admin_locales() -> &'static [AdminLocale] {
    &ADMIN_LOCALES
}

pub fn find_admin_locale(code: &str) -> Option<&'static AdminLocale> {
    admin_locales().iter().find(|locale| locale.code == code)
}

/// The Label `<group>.<key>` in `locale`, else in English: for what the server writes itself, such as page titles.
pub fn admin_label<'a>(locale: &str, group: &str, key: &str, fallback: &'a str) -> &'a str {
    label_in(admin_locales(), locale, group, key).unwrap_or(fallback)
}

fn label_in<'a>(locales: &'a [AdminLocale], locale: &str, group: &str, key: &str) -> Option<&'a str> {
    catalog_translation(locale, |code| {
        locales.iter().find(|locale| locale.code == code)?.catalog[group][key].as_str()
    })
}

/// A browser tag such as `it-CH` selects `it`. Use English without a matching language.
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

    tags.iter()
        .find_map(|(tag, _)| {
            let code = tag.split('-').next()?;
            admin_locales()
                .iter()
                .find(|locale| locale.code.eq_ignore_ascii_case(code))
        })
        .map_or("en", |locale| &locale.code)
}

#[cfg(test)]
mod tests {
    use super::{label_in, locales_with_catalogs, preferred_admin_locale};
    use crate::languages::Language;

    #[test]
    fn only_listed_two_letter_languages_with_a_catalog_are_available() {
        let languages = ["fr", "fr-CA", "ace", "it"].map(|code| Language {
            code: code.into(),
            native: code.into(),
            active: false,
        });
        let catalogs = [("fr", "{}"), ("fr-CA", "{}"), ("ace", "{}"), ("xx", "{}")];
        let locales = locales_with_catalogs(&languages, &catalogs);
        assert_eq!(
            locales.iter().map(|locale| locale.code.as_str()).collect::<Vec<_>>(),
            ["fr"]
        );
    }

    #[test]
    fn a_missing_or_blank_label_is_shown_in_english() {
        let languages = ["en", "it"].map(|code| Language {
            code: code.into(),
            native: code.into(),
            active: false,
        });
        let catalogs = [
            (
                "en",
                r#"{"section":{"missing":"News","empty":"Tags","spaces":"Roles","valid":"Articles"}}"#,
            ),
            ("it", r#"{"section":{"empty":"","spaces":" \t","valid":"Articoli"}}"#),
        ];
        let locales = locales_with_catalogs(&languages, &catalogs);
        for (key, expected) in [
            ("missing", Some("News")),
            ("empty", Some("Tags")),
            ("spaces", Some("Roles")),
            ("valid", Some("Articoli")),
            ("unknown", None),
        ] {
            assert_eq!(label_in(&locales, "it", "section", key), expected, "{key}");
        }
    }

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

//! The languages of `resources/languages.json`, from which the Website Locales and the Admin Locales are chosen.

use std::sync::LazyLock;

use serde::Deserialize;

/// Each website Label catalog as its language code and its JSON, written by `build.rs`.
const WEBSITE_CATALOGS: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/website_catalogs.rs"));

#[derive(Deserialize)]
pub(crate) struct Language {
    pub code: String,
    /// The name of the language in the language itself.
    pub native: String,
    /// Whether the website can be offered in it: `WebsiteLocales` decides which languages are served. The Admin Locales
    /// do not depend on it.
    #[serde(default)]
    pub active: bool,
}

impl Language {
    /// The native name, capitalized to stand alone in a select.
    pub(crate) fn title(&self) -> String {
        let mut letters = self.native.chars();
        letters
            .next()
            .map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
    }

    /// Whether the website has Labels of its own in it, instead of the English ones.
    pub(crate) fn has_website_labels(&self) -> bool {
        WEBSITE_CATALOGS.iter().any(|(code, _)| *code == self.code)
    }
}

static LANGUAGES: LazyLock<Vec<Language>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../resources/languages.json")).expect("a valid list of languages")
});

pub(crate) fn languages() -> &'static [Language] {
    &LANGUAGES
}

pub(crate) fn find_language(code: &str) -> Option<&'static Language> {
    languages().iter().find(|language| language.code == code)
}

/// Application catalogs fall back to English when a translation is missing or blank.
pub(crate) fn catalog_translation<'a>(locale: &str, lookup: impl Fn(&str) -> Option<&'a str>) -> Option<&'a str> {
    [locale, "en"]
        .into_iter()
        .find_map(|code| lookup(code).filter(|text| !text.trim().is_empty()))
}

/// The website Label `<group>.<key>` in `locale`, else in English: for what the server writes itself.
pub(crate) fn website_label(locale: &str, group: &str, key: &str) -> Option<String> {
    catalog_translation(locale, |code| {
        let (_, catalog) = WEBSITE_LABELS.iter().find(|(catalog, _)| *catalog == code)?;
        catalog[group][key].as_str()
    })
    .map(str::to_owned)
}

static WEBSITE_LABELS: LazyLock<Vec<(&'static str, serde_json::Value)>> = LazyLock::new(|| {
    WEBSITE_CATALOGS
        .iter()
        .filter_map(|(code, json)| Some((*code, serde_json::from_str(json).ok()?)))
        .collect()
});

/// The codes of the languages marked active, in the order of the list.
pub(crate) fn active_languages() -> Vec<String> {
    languages()
        .iter()
        .filter(|language| language.active)
        .map(|language| language.code.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{Language, catalog_translation, languages};

    #[test]
    fn only_nonblank_catalog_translations_override_english() {
        for (translation, expected) in [
            (None, "contacts"),
            (Some(""), "contacts"),
            (Some("  \t\n"), "contacts"),
            (Some("contatti"), "contatti"),
        ] {
            let path = catalog_translation("it", |code| match code {
                "it" => translation,
                "en" => Some("contacts"),
                _ => None,
            });
            assert_eq!(path, Some(expected));
        }
        assert_eq!(catalog_translation("it", |_| Some(" ")), None);
    }

    #[test]
    fn a_language_is_active_only_when_marked() {
        let languages: Vec<Language> = serde_json::from_str(
            r#"[{"code":"fr","native":"français","active":true},{"code":"de","native":"Deutsch"}]"#,
        )
        .unwrap();
        assert_eq!(
            languages.iter().map(|language| language.active).collect::<Vec<_>>(),
            [true, false]
        );
    }

    #[test]
    fn the_list_has_each_code_once() {
        let mut codes = HashSet::new();
        for language in languages() {
            assert!(codes.insert(&language.code), "{} is listed twice", language.code);
        }
    }
}

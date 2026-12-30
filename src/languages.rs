//! The languages of `resources/languages.json`, from which the Website Locales and the Admin Locales are chosen.

use std::sync::LazyLock;

use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Language {
    pub code: String,
    /// The name of the language in the language itself.
    pub native: String,
}

impl Language {
    /// The native name, capitalized to stand alone in a select.
    pub(crate) fn title(&self) -> String {
        let mut letters = self.native.chars();
        letters
            .next()
            .map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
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

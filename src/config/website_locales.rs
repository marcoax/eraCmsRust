use laravel::config::Section;

use crate::languages::find_language;

/// What the `locale` columns hold.
const MAX_CODE_LENGTH: usize = 10;

#[derive(Clone, Section)]
pub(crate) struct WebsiteLocales {
    #[env("WEBSITE_LOCALES", separator = ",", default = vec!["en".into(), "it".into()])]
    pub locales: Vec<String>,
    #[env("WEBSITE_PRIMARY_LOCALE", default = "en")]
    pub primary: String,
}

impl WebsiteLocales {
    /// Refuses at start what the website could not serve.
    pub fn validate(&self) {
        assert!(!self.locales.is_empty(), "WEBSITE_LOCALES must list a language");
        for (position, locale) in self.locales.iter().enumerate() {
            assert!(
                find_language(locale).is_some(),
                "WEBSITE_LOCALES: `{locale}` is not a language of resources/languages.json",
            );
            assert!(
                locale.len() <= MAX_CODE_LENGTH,
                "WEBSITE_LOCALES: `{locale}` is longer than the {MAX_CODE_LENGTH} characters a language code is stored in",
            );
            assert!(
                !self.locales[..position].contains(locale),
                "WEBSITE_LOCALES lists `{locale}` more than once",
            );
        }
        assert!(
            self.locales.contains(&self.primary),
            "WEBSITE_PRIMARY_LOCALE `{}` must be listed in WEBSITE_LOCALES",
            self.primary,
        );
    }

    pub fn is_multilingual(&self) -> bool {
        self.locales.len() > 1
    }

    pub fn secondary(&self) -> impl Iterator<Item = &str> {
        self.locales
            .iter()
            .filter(move |locale| *locale != &self.primary)
            .map(String::as_str)
    }

    /// A website address in this Website Locale: with more than one, every address carries its own.
    pub fn address(&self, locale: &str, path: &str) -> String {
        if self.is_multilingual() {
            format!("/{locale}/{path}")
        } else {
            format!("/{path}")
        }
    }

    pub fn for_path<'a>(&'a self, path: &'a str) -> (&'a str, &'a str) {
        if self.is_multilingual()
            && let Some(path) = path.strip_prefix('/')
        {
            let segment = path.split('/').next().unwrap_or_default();
            if self.locales.iter().any(|locale| locale == segment) {
                let suffix = &path[segment.len()..];
                return (segment, if suffix.is_empty() { "/" } else { suffix });
            }
        }
        (&self.primary, path)
    }
}

use laravel::config::Section;

#[derive(Clone, Section)]
pub(crate) struct WebsiteLocales {
    #[env("WEBSITE_LOCALES", separator = ",", default = vec!["en".into(), "it".into()])]
    pub locales: Vec<String>,
    #[env("WEBSITE_PRIMARY_LOCALE", default = "en")]
    pub primary: String,
}

impl WebsiteLocales {
    pub fn validate(&self) {
        assert!(
            self.locales.contains(&self.primary),
            "WEBSITE_PRIMARY_LOCALE `{}` must be listed in WEBSITE_LOCALES",
            self.primary,
        );
        assert!(
            matches!(self.locales.as_slice(), [locale] if matches!(locale.as_str(), "en" | "it"))
                || matches!(self.locales.as_slice(), [first, second] if matches!((first.as_str(), second.as_str()), ("en", "it") | ("it", "en"))),
            "WEBSITE_LOCALES must list en, it, or both without duplicates",
        );
    }

    pub fn is_multilingual(&self) -> bool {
        self.locales.len() > 1
    }

    pub fn secondary(&self) -> Option<&str> {
        self.locales
            .iter()
            .find(|locale| *locale != &self.primary)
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

use laravel::config::Env;

/// What the `locale` columns hold.
const MAX_CODE_LENGTH: usize = 10;

/// The Website Locales: the languages marked active in `resources/languages.json`, or the Primary Locale alone when the
/// installation turns the multilingual website off.
#[derive(Clone)]
pub(crate) struct WebsiteLocales {
    /// The active languages, whether or not the website is multilingual.
    pub active: Vec<String>,
    pub locales: Vec<String>,
    pub primary: String,
}

impl WebsiteLocales {
    /// Panics on a leftover `WEBSITE_LOCALES`: ignoring it would turn a website in one language into a multilingual one
    /// and change its addresses.
    pub fn from_env(env: &Env, active: Vec<String>) -> Self {
        assert!(
            env.get::<String>("WEBSITE_LOCALES").is_none(),
            "WEBSITE_LOCALES is no longer used: the website languages are the ones marked active in \
             resources/languages.json. Remove it and set ERACMS_LANG_ENABLED (`false` for a website in one language, \
             `true` for all the active ones) and WEBSITE_PRIMARY_LOCALE (the only or first language) instead",
        );
        let primary = env
            .get("WEBSITE_PRIMARY_LOCALE")
            .unwrap_or_else(|| default_primary(&active));
        let locales = if env.get("ERACMS_LANG_ENABLED").unwrap_or(true) {
            active.clone()
        } else {
            vec![primary.clone()]
        };

        Self {
            active,
            locales,
            primary,
        }
    }

    /// Refuses at start what the website could not serve.
    pub fn validate(&self) {
        for code in &self.active {
            assert!(
                code.len() <= MAX_CODE_LENGTH,
                "resources/languages.json: `{code}` cannot be active, it is longer than the {MAX_CODE_LENGTH} \
                 characters a language code is stored in",
            );
        }
        assert!(
            self.active.contains(&self.primary),
            "WEBSITE_PRIMARY_LOCALE `{}` is not an active language. Set one of: {}. To use another, mark it active in \
             resources/languages.json and rebuild",
            self.primary,
            self.active.join(", "),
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

/// English, or the first active language where English is not active.
fn default_primary(active: &[String]) -> String {
    active
        .iter()
        .find(|code| *code == "en")
        .or(active.first())
        .map_or_else(|| "en".to_owned(), Clone::clone)
}

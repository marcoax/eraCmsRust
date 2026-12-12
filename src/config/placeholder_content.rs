use laravel::config::Section;

#[derive(Clone, Section)]
pub(crate) struct PlaceholderContent {
    #[env("ERACMS_PLACEHOLDER_CONTENT", default = false)]
    pub enabled: bool,
    #[env("APP_LOCALE", default = "en")]
    pub locale: String,
    #[env("APP_FALLBACK_LOCALE", default = "en")]
    pub fallback_locale: String,
    #[env("ERACMS_PLACEHOLDER_DIRECTORY", default = "resources/placeholder-content")]
    pub directory: String,
}

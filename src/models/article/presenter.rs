use super::{ArticleTranslation, HOME_SLUG, is_reserved_slug};
use crate::config::website_locales::WebsiteLocales;
use crate::models::Translation;

impl ArticleTranslation {
    /// The address of this text's page on the website, Home sitting at the root of its Website Locale.
    ///
    /// `None` without a slug, and with a single Website Locale for a reserved slug saved before such slugs were
    /// refused: that address belongs to another part of the website. The page itself shows only once Published.
    pub fn page_path(&self) -> Option<String> {
        if !self.is_available() {
            return None;
        }
        let slug = self.slug.as_deref().filter(|slug| !slug.trim().is_empty())?;
        let config = laravel::config();
        let locales = config.section::<WebsiteLocales>();
        if !locales.is_multilingual() && is_reserved_slug(slug) {
            return None;
        }
        let path = if slug == HOME_SLUG { "" } else { slug };

        Some(locales.address(&self.locale, path))
    }
}

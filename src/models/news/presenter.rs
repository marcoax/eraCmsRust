use super::NewsTranslation;
use crate::config::website_locales::WebsiteLocales;
use crate::config::website_routes;
use crate::models::Sluggable;

impl NewsTranslation {
    /// The address of this text's page on the website, `None` without a slug. The page shows only while visible.
    pub fn page_path(&self) -> Option<String> {
        let slug = self.public_slug()?;
        let path = website_routes::NEWS.resolve(&self.locale, &[("news", slug)])?;

        Some(
            laravel::config()
                .section::<WebsiteLocales>()
                .address(&self.locale, &path),
        )
    }
}

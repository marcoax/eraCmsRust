use super::{ArticleTranslation, ArticleTranslationBuilder};
use crate::config::admin_path::{AdminPath, RESERVED_PREFIXES};
use crate::config::website_locales::WebsiteLocales;

/// With a single Website Locale, pages sit at `/{slug}` beside the application's own first path segments, which win.
pub(crate) fn is_reserved_slug(slug: &str) -> bool {
    RESERVED_PREFIXES.contains(&slug) || laravel::config().section::<AdminPath>().prefix.as_str() == slug
}

impl ArticleTranslation {
    /// The text in `locale` of the Published Article with this slug in the Primary Locale, without content fallback.
    pub async fn page_by_primary_slug(locale: &str, primary_slug: &str) -> laravel::Result<Option<ArticleTranslation>> {
        let config = laravel::config();
        let primary = &config.section::<WebsiteLocales>().primary;
        let Some(page) = ArticleTranslation::query()
            .published_in(primary)
            .by_slug(primary_slug)
            .first()
            .await?
        else {
            return Ok(None);
        };
        if locale == primary {
            return Ok(Some(page));
        }

        ArticleTranslation::query()
            .published_in(locale)
            .filter(ArticleTranslation::article_id.eq(page.article_id))
            .first()
            .await
    }
}

use laravel::db::Builder;
use laravel::model::Column;

use super::{Article, ArticleTranslation};
use crate::config::website_locales::WebsiteLocales;
use crate::models::HasActiveStatus;

impl HasActiveStatus for Article {
    fn active_column() -> Column<Self, bool> {
        Self::is_active
    }
}

pub trait ArticleBuilder {
    /// `None` keeps the root Articles, those without a parent.
    fn children_of(self, parent_id: Option<u64>) -> Self;

    /// By `sort`, then by `id`.
    fn in_reading_order(self) -> Self;
}

impl ArticleBuilder for Builder<Article> {
    fn children_of(self, parent_id: Option<u64>) -> Self {
        self.filter(match parent_id {
            Some(parent_id) => Article::parent_id.eq(parent_id),
            None => Article::parent_id.is_null(),
        })
    }

    fn in_reading_order(self) -> Self {
        self.order_by(Article::sort).order_by(Article::id)
    }
}

pub trait ArticleTranslationBuilder {
    /// The texts in this Website Locale of the Published Articles: an Article without one does not exist in that locale.
    fn published_in(self, locale: &str) -> Self;

    fn by_slug(self, slug: &str) -> Self;
}

impl ArticleTranslationBuilder for Builder<ArticleTranslation> {
    fn published_in(self, locale: &str) -> Self {
        self.filter(ArticleTranslation::locale.eq(locale))
            .has_where(ArticleTranslation::article, Article::is_active.eq(true))
    }

    fn by_slug(self, slug: &str) -> Self {
        self.filter(ArticleTranslation::slug.eq(slug))
    }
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

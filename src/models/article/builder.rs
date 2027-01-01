use laravel::db::Builder;
use laravel::model::Column;

use super::{Article, ArticleTranslation};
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

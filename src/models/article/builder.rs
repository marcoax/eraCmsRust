use laravel::db::Builder;
use laravel::model::Column;

use super::{Article, ArticleTranslation};
use crate::models::{HasActiveStatus, StatusBuilder, TranslationBuilder, TranslationQuery};

impl HasActiveStatus for Article {
    fn active_column() -> Column<Self, bool> {
        Self::is_active
    }
}

pub trait ArticleBuilder {
    fn published(self, locale: &str) -> Self;

    /// `None` keeps the root Articles, those without a parent.
    fn children_of(self, parent_id: Option<u64>) -> Self;

    /// By `sort`, then by `id`.
    fn in_reading_order(self) -> Self;
}

impl ArticleBuilder for Builder<Article> {
    fn published(self, locale: &str) -> Self {
        self.active().has_translation(locale)
    }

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
    fn published(self) -> Self;
}

impl ArticleTranslationBuilder for Builder<ArticleTranslation> {
    fn published(self) -> Self {
        self.available()
            .has_where(ArticleTranslation::article, Article::active_column().eq(true))
    }
}

impl crate::models::Sluggable for ArticleTranslation {
    fn slug_column() -> laravel::model::Column<Self, Option<String>> {
        Self::slug
    }
}

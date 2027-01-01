use laravel::db::{Builder, Condition};
use laravel::model::Column;

use super::{Article, ArticleTranslation};
use crate::models::{HasActiveStatus, TranslationBuilder, TranslationQuery};

impl HasActiveStatus for Article {
    fn active_column() -> Column<Self, bool> {
        Self::is_active
    }
}

impl Article {
    fn publication_condition() -> Condition {
        Self::is_active.eq(true)
    }
}

pub trait ArticleBuilder {
    fn published(self, locale: &str) -> Self;

    /// By `sort`, then by `id`.
    fn in_reading_order(self) -> Self;
}

impl ArticleBuilder for Builder<Article> {
    fn published(self, locale: &str) -> Self {
        self.filter(Article::publication_condition()).has_translation(locale)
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
            .has_where(ArticleTranslation::article, Article::publication_condition())
    }
}

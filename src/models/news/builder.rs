use laravel::db::{self, Builder, Condition};

use super::{News, NewsTranslation};
use crate::models::{HasTranslations, TranslationQuery};

impl News {
    fn publication_conditions() -> laravel::Result<Condition> {
        let reached = Self::published_at.is_null() | Self::published_at.le(crate::admin_list::today()?);
        Ok(Self::is_active.eq(true) & reached)
    }

    pub(crate) fn visible_in(locale: &str) -> laravel::Result<Condition> {
        Ok(Self::publication_conditions()? & Self::available_in(locale))
    }
}

pub trait NewsBuilder: Sized {
    fn published(self, locale: &str) -> laravel::Result<Self>;
    fn newest_first(self) -> Self;
}

impl NewsBuilder for Builder<News> {
    fn published(self, locale: &str) -> laravel::Result<Self> {
        Ok(self.filter(News::visible_in(locale)?))
    }

    fn newest_first(self) -> Self {
        self.order_by(db::raw!("coalesce(news.published_at, news.created_at)").desc())
            .order_by(News::id.desc())
    }
}

pub trait NewsTranslationBuilder: Sized {
    fn published(self) -> laravel::Result<Self>;
}

impl NewsTranslationBuilder for Builder<NewsTranslation> {
    fn published(self) -> laravel::Result<Self> {
        Ok(self
            .available()
            .has_where(NewsTranslation::news, News::publication_conditions()?))
    }
}

impl crate::models::Sluggable for NewsTranslation {
    fn slug_column() -> laravel::model::Column<Self, Option<String>> {
        Self::slug
    }
}

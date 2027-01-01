use laravel::db::{self, Builder, Condition};
use laravel::model::Relation;

use super::{News, NewsTranslation};
use crate::models::{HasTranslations, Tag, TranslationBuilder, TranslationQuery};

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

    /// Loads what a News card draws: the text in `locale` and the tags with their translations.
    fn with_card_texts(self, locale: &str) -> Self;
}

impl NewsBuilder for Builder<News> {
    fn published(self, locale: &str) -> laravel::Result<Self> {
        Ok(self.filter(News::visible_in(locale)?))
    }

    fn newest_first(self) -> Self {
        self.order_by(db::raw!("coalesce(news.published_at, news.created_at)").desc())
            .order_by(News::id.desc())
    }

    fn with_card_texts(self, locale: &str) -> Self {
        self.with_locale(locale).with(News::tags.with(Tag::translations))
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

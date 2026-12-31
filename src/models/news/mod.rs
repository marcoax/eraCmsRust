use laravel::db::{self, Builder, Condition};
use laravel::model::{BelongsTo, BelongsToMany, Changes, Draft, HasMany, HasOne, Relation, model};
use laravel::time::{Timestamp, civil::Date};
use laravel::validation::{Rule, Validate};

use super::Tag;
use super::tag::taggable;
use super::translated_text::{no_reserved_slug, translated_fields};
use crate::config::website_locales::WebsiteLocales;
use crate::config::website_routes;

mod factory;
mod fields;
mod form;
mod input;
mod list;

pub use input::NewsInput;

#[model(table = "news")]
pub struct News {
    pub id: u64,
    pub published_at: Option<Date>,
    pub link: Option<String>,
    pub video: Option<String>,
    pub image_media_id: Option<u64>,
    pub doc_media_id: Option<u64>,
    pub sort: Option<i32>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<NewsTranslation>,
    #[has_one(filter = NewsTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<NewsTranslation>,
    #[belongs_to_many(table = "news_tag")]
    pub tags: BelongsToMany<Tag>,
}

taggable!(News);

translated_fields! {
    record: News,
    translation: NewsTranslation(news_id, news),
    text_input: NewsTextInput,
    input: NewsInput,
    text_fields: {
        #[validate(max_length(255), label = "subtitle")]
        subtitle,
        #[validate(label = "description")]
        description,
    },
    slug_and_seo: slug(Some(no_reserved_slug)),
    rich_text: [description],
}

impl News {
    /// The News visible in this Website Locale, newest first: an undated one by its creation date, then by id.
    pub fn visible(locale: &str) -> laravel::Result<Builder<News>> {
        Ok(News::query()
            .filter(News::visible_in(locale)?)
            .order_by(db::raw!("coalesce(news.published_at, news.created_at)").desc())
            .order_by(News::id.desc()))
    }

    /// Active, its publication date missing or reached, and with a title in this locale: there is no fallback.
    /// Keep the conditions on the text the same as in [`News::visible_text`].
    pub(super) fn visible_in(locale: &str) -> laravel::Result<Condition> {
        let reached = News::published_at.is_null() | News::published_at.le(crate::admin_list::today()?);
        let titled =
            News::translations.exists_where(NewsTranslation::locale.eq(locale) & NewsTranslation::title.ne(""));

        Ok(News::is_active.eq(true) & reached & titled)
    }

    /// The text that shows this News in this Website Locale, for a News already read as visible in another one: the
    /// part of [`News::visible_in`] that depends on the locale. It needs the translations loaded.
    pub(crate) fn visible_text(&self, locale: &str) -> Option<&NewsTranslation> {
        self.translations
            .iter()
            .find(|text| text.locale == locale && !text.title.is_empty())
    }
}

impl NewsTranslation {
    /// The address of this text's page on the website, `None` without a slug. The page shows only while visible.
    pub fn page_path(&self) -> Option<String> {
        let path = website_routes::NEWS.resolve(&self.locale, &[("news", self.slug.as_deref()?)])?;

        Some(
            laravel::config()
                .section::<WebsiteLocales>()
                .address(&self.locale, &path),
        )
    }
}

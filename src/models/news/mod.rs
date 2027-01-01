use laravel::model::{BelongsTo, BelongsToMany, Changes, Draft, HasMany, HasOne, model};
use laravel::time::{Timestamp, civil::Date};
use laravel::validation::{Rule, Validate};

use super::Tag;
use super::tag::taggable;
use super::translated_text::{no_reserved_slug, translated_fields};
use crate::config::website_locales::WebsiteLocales;

mod builder;
mod factory;
mod fields;
mod form;
mod input;
mod list;
mod presenter;

pub use builder::{NewsBuilder, NewsTranslationBuilder};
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
    #[has_one]
    pub localized_translation: HasOne<Option<NewsTranslation>>,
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
    localized: localized_translation,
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

impl super::Sluggable for NewsTranslation {
    fn slug_column() -> laravel::model::Column<Self, Option<String>> {
        Self::slug
    }

    fn slug(&self) -> Option<&str> {
        self.slug.as_deref()
    }
}

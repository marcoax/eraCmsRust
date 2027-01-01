use laravel::model::{BelongsTo, BelongsToMany, HasMany, HasOne, model};
use laravel::time::Timestamp;
use laravel::validation::{Rule, Validate};

use super::News;
use crate::config::website_locales::WebsiteLocales;

mod factory;
mod fields;
mod form;
mod input;
mod list;
mod taggable;

pub use factory::TagFactory;
pub use input::TagInput;
pub(super) use taggable::taggable;

#[model]
pub struct Tag {
    pub id: u64,
    pub slug: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_one]
    pub localized_translation: HasOne<Option<TagTranslation>>,
    #[has_many]
    pub translations: HasMany<TagTranslation>,
    #[has_one(filter = TagTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<Option<TagTranslation>>,
    #[belongs_to_many(table = "news_tag")]
    pub news: BelongsToMany<News>,
}

impl Tag {
    /// The tags with at least one News visible in this Website Locale.
    pub fn with_visible_news(locale: &str) -> laravel::Result<laravel::db::Builder<Tag>> {
        Ok(Tag::query().has_where(Tag::news, News::visible_in(locale)?))
    }
}

super::translated_text::translated_fields! {
    record: Tag,
    translation: TagTranslation(tag_id, tag),
    localized: localized_translation,
    text_input: TagTextInput,
    input: TagInput,
    text_fields: {},
}

impl crate::models::Sluggable for Tag {
    fn slug_column() -> laravel::model::Column<Self, Option<String>> {
        Self::slug
    }
}

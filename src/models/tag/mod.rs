use laravel::model::{BelongsTo, HasMany, HasOne, model};
use laravel::time::Timestamp;
use laravel::validation::{Rule, Validate};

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
    #[has_many]
    pub translations: HasMany<TagTranslation>,
    #[has_one(filter = TagTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<Option<TagTranslation>>,
}

super::translated_text::translated_fields! {
    record: Tag,
    translation: TagTranslation(tag_id, tag),
    text_input: TagTextInput,
    input: TagInput,
    text_fields: {},
}

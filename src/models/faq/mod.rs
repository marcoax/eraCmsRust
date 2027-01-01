use laravel::model::{BelongsTo, Changes, Draft, HasMany, HasOne, model};
use laravel::time::Timestamp;
use laravel::validation::{Rule, Validate};

use super::translated_text::translated_fields;
use crate::config::website_locales::WebsiteLocales;

mod factory;
mod fields;
mod form;
mod input;
mod list;

pub use input::FaqInput;

#[model]
pub struct Faq {
    pub id: u64,
    pub image_media_id: Option<u64>,
    pub sort: Option<i32>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_one]
    pub localized_translation: HasOne<Option<FaqTranslation>>,
    #[has_many]
    pub translations: HasMany<FaqTranslation>,
    #[has_one(filter = FaqTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<FaqTranslation>,
}

// A FAQ has no slug column, so the `slug` of this block stays empty.
translated_fields! {
    record: Faq,
    translation: FaqTranslation(faq_id, faq),
    localized: localized_translation,
    text_input: FaqTextInput,
    input: FaqInput,
    text_fields: {
        #[validate(label = "description")]
        description,
    },
    slug_and_seo: slug(None),
    rich_text: [description],
}

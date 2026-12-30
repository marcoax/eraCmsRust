use laravel::model::{BelongsTo, Changes, Draft, HasMany, HasOne, model};
use laravel::time::Timestamp;
use laravel::validation::{Rule, Validate};

use super::page_link::PageLink;
use super::translated_text::translated_fields;
use crate::config::website_locales::WebsiteLocales;

mod builder;
mod factory;
mod fields;
mod form;
mod input;
mod list;

pub use input::HpSliderInput;

/// A slide of the website's home page.
#[model]
pub struct HpSlider {
    pub id: u64,
    pub image_media_id: Option<u64>,
    pub sort: Option<i32>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<HpSliderTranslation>,
    #[has_one(filter = HpSliderTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<HpSliderTranslation>,
}

translated_fields! {
    record: HpSlider,
    translation: HpSliderTranslation(hp_slider_id, hp_slider),
    text_input: HpSliderTextInput,
    input: HpSliderInput,
    text_fields: {
        #[validate(label = "description")]
        description,
        #[validate(max_length(512), PageLink, label = "link")]
        link,
        #[validate(max_length(255), label = "btn title")]
        btn_title,
    },
    rich_text: [description],
}

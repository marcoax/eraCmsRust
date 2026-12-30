use laravel::model::{BelongsTo, Changes, Draft, HasMany, HasOne, model};
use laravel::time::{Timestamp, civil::Date};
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

pub use factory::WidgetFactory;
pub use input::WidgetInput;

#[model]
pub struct Widget {
    pub id: u64,
    pub code: Option<String>,
    pub image_media_id: Option<u64>,
    pub icon: Option<String>,
    #[default]
    pub is_active: bool,
    #[default]
    pub is_one_time: bool,
    pub date_start: Option<Date>,
    pub date_end: Option<Date>,
    pub sort: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<WidgetTranslation>,
    #[has_one(filter = WidgetTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<WidgetTranslation>,
}

translated_fields! {
    record: Widget,
    translation: WidgetTranslation(widget_id, widget),
    text_input: WidgetTextInput,
    input: WidgetInput,
    text_fields: {
        #[validate(max_length(255), label = "subtitle")]
        subtitle,
        #[validate(max_length(255), label = "btn title")]
        btn_title,
        #[validate(label = "description")]
        description,
        #[validate(max_length(255), PageLink, label = "link")]
        link,
    },
    rich_text: [description],
}

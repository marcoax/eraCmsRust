use laravel::model::{BelongsTo, HasMany, HasOne, model};
use laravel::time::Timestamp;
use laravel::validation::{Rule, Validate};

use crate::config::website_locales::WebsiteLocales;

mod builder;
mod factory;
mod fields;
mod form;
mod input;
mod list;

pub use factory::MetricFactory;
pub(crate) use fields::{UNIT, VALUE, ValueField};
pub use input::MetricInput;

#[model]
pub struct Metric {
    pub id: u64,
    pub value: i32,
    pub unit: Option<String>,
    pub sort: Option<i32>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<MetricTranslation>,
    #[has_one(filter = MetricTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<MetricTranslation>,
}

super::translated_text::translated_fields! {
    record: Metric,
    translation: MetricTranslation(metric_id, metric),
    text_input: MetricTextInput,
    input: MetricInput,
    text_fields: {},
}

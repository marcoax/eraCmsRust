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

pub use builder::DomainBuilder;
pub use factory::DomainFactory;
pub(crate) use fields::{DOMAIN, VALUE};
pub use input::DomainInput;

#[model]
pub struct Domain {
    pub id: u64,
    pub domain: String,
    pub value: String,
    #[default]
    pub sort: i32,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<DomainTranslation>,
    #[has_one(filter = DomainTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<DomainTranslation>,
}

super::translated_text::translated_fields! {
    record: Domain,
    translation: DomainTranslation(domain_id, domain),
    text_input: DomainTextInput,
    input: DomainInput,
    text_fields: {},
}

use laravel::model::{BelongsTo, HasMany, HasOne, model};
use laravel::time::Timestamp;
use laravel::validation::{Rule, Validate};

use super::translated_text::translated_fields;
use crate::config::website_locales::WebsiteLocales;

mod factory;
mod fields;
mod form;
mod input;
mod list;

pub use input::CategoryInput;

/// What a Project is filed under. The other eraCms PHP fields are #206.
#[model]
pub struct Category {
    pub id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<CategoryTranslation>,
    #[has_one(filter = CategoryTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<Option<CategoryTranslation>>,
}

translated_fields! {
    record: Category,
    translation: CategoryTranslation(category_id, category),
    text_input: CategoryTextInput,
    input: CategoryInput,
    text_fields: {},
}

use laravel::model::{BelongsTo, Changes, Draft, HasMany, HasOne, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::validation::{Rule, Validate};

use super::Category;
use super::translated_text::{no_reserved_slug, translated_fields};
use crate::config::website_locales::WebsiteLocales;

mod factory;
mod fields;
mod form;
mod input;
mod list;
mod presenter;

pub use input::ProductInput;

/// An item of the shop.
#[model]
pub struct Product {
    pub id: u64,
    pub category_id: Option<u64>,
    /// The SKU.
    pub code: Option<String>,
    pub ean13: Option<String>,
    pub price: Option<Decimal>,
    /// The price before a discount.
    pub full_price: Option<Decimal>,
    pub image_media_id: Option<u64>,
    pub doc_media_id: Option<u64>,
    pub video: Option<String>,
    #[default]
    pub quantity: i32,
    #[default]
    pub quantity_step: i32,
    #[default]
    pub min_quantity: i32,
    pub max_quantity: Option<i32>,
    pub sort: Option<i32>,
    #[default]
    pub on_sale: bool,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<ProductTranslation>,
    #[has_one(filter = ProductTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<ProductTranslation>,
    #[belongs_to]
    pub category: BelongsTo<Option<Category>>,
}

translated_fields! {
    record: Product,
    translation: ProductTranslation(product_id, product),
    text_input: ProductTextInput,
    input: ProductInput,
    text_fields: {
        #[validate(max_length(255), label = "permalink")]
        permalink,
        #[validate(max_length(255), label = "subtitle")]
        subtitle,
        #[validate(label = "description")]
        description,
    },
    slug_and_seo: slug(Some(no_reserved_slug)),
    generated_when_blank: { permalink: Product::full_slug },
    rich_text: [description],
}

use super::{
    Article,
    translated_text::{no_reserved_slug, translated_fields},
};
use crate::config::website_locales::WebsiteLocales;
use laravel::model::{BelongsTo, BelongsToMany, Changes, Draft, HasMany, HasOne, model};
use laravel::numeric::Decimal;
use laravel::time::{
    Timestamp,
    civil::{Date, Time},
};
use laravel::validation::{Rule, Validate};

mod factory;
mod fields;
mod form;
mod input;
mod list;

pub use factory::ExampleFactory;
pub use input::ExampleInput;

#[model]
pub struct Example {
    pub id: u64,
    pub article_id: Option<u64>,
    pub article_2_id: Option<u64>,
    pub article_3_id: Option<u64>,
    pub date: Option<Date>,
    pub date_start: Option<Date>,
    pub date_end: Option<Date>,
    pub time: Option<Time>,
    pub lat: Option<Decimal>,
    pub lng: Option<Decimal>,
    pub code: Option<String>,
    pub color: Option<String>,
    pub link: Option<String>,
    pub image_media_id: Option<u64>,
    pub doc_media_id: Option<u64>,
    pub image_crop_media_id: Option<u64>,
    #[default]
    pub sort: i32,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<ExampleTranslation>,
    #[has_one(filter = ExampleTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<ExampleTranslation>,
    #[belongs_to_many(table = "example_article")]
    pub articles: BelongsToMany<Article>,
}
translated_fields! {
    record: Example,
    translation: ExampleTranslation(example_id, example),
    text_input: ExampleTextInput,
    input: ExampleInput,
    text_fields: {
        #[validate(label = "description 2")]
        description_2,
        #[validate(label = "description")]
        description,
    },
    slug_and_seo: slug(Some(no_reserved_slug)),
    rich_text: [description_2],
}

use laravel::db::{Builder, Selection};
use laravel::model::{BelongsTo, Changes, Column, Draft, HasMany, HasOne, model};
use laravel::time::Timestamp;
use laravel::validation::{Rule, Validate};

use super::translated_text::{no_reserved_slug, translated_fields};
use super::{HasTree, Product, TranslationBuilder};
use crate::admin_form::RelationOption;
use crate::config::website_locales::WebsiteLocales;

mod factory;
mod fields;
mod form;
mod input;
mod list;

pub use input::CategoryInput;

/// What a Project or a Product is filed under. Categories nest through `parent_id`.
#[model]
pub struct Category {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub image_media_id: Option<u64>,
    pub sort: Option<i32>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[has_many]
    pub translations: HasMany<CategoryTranslation>,
    #[has_one(filter = CategoryTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))]
    pub translation: HasOne<Option<CategoryTranslation>>,
    #[has_many]
    pub products: HasMany<Product>,
}

translated_fields! {
    record: Category,
    translation: CategoryTranslation(category_id, category),
    text_input: CategoryTextInput,
    input: CategoryInput,
    text_fields: {
        #[validate(label = "description")]
        description,
    },
    slug_and_seo: slug(Some(no_reserved_slug)),
    rich_text: [description],
}

impl HasTree for Category {
    const MISSING_PARENT: &'static str = "form.invalidCategory";
    const PARENT_CYCLE: &'static str = "form.categoryCycle";

    fn id_column() -> Column<Self, u64> {
        Self::id
    }

    fn parent_column() -> Column<Self, Option<u64>> {
        Self::parent_id
    }

    fn node_id(&self) -> u64 {
        self.id
    }

    fn tree_query() -> Builder<Self> {
        Self::query()
    }

    fn sort_position() -> Option<Selection> {
        Some(Self::sort.into())
    }
}

impl Category {
    /// The Categories a relation offers, by title in the Primary Locale.
    pub(super) async fn options() -> laravel::Result<Vec<RelationOption>> {
        let titles = Category::query().titles().await?;

        Ok(titles
            .into_iter()
            .map(|(value, label)| RelationOption { value, label })
            .collect())
    }
}

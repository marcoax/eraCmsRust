use laravel::db::{Builder, Condition};
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use super::HasTranslations;
use crate::config::website_locales::WebsiteLocales;

/// What a Project is filed under. Its Admin Section, with the rest of the eraCms PHP fields, is #206.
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

#[model]
pub struct CategoryTranslation {
    pub id: u64,
    pub category_id: u64,
    pub locale: String,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub category: BelongsTo<Category>,
}

impl HasTranslations for Category {
    type Translation = CategoryTranslation;

    fn translation_link(locale: &str) -> Condition {
        CategoryTranslation::category_id.eq(Self::id) & CategoryTranslation::locale.eq(locale)
    }

    fn load_primary_translation(query: Builder<Self>) -> Builder<Self> {
        query.with(Self::translation)
    }

    fn primary_title(&self) -> &str {
        self.translation.as_ref().map_or("", |text| &text.title)
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            translation: CategoryTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
            },
        })
    }
}

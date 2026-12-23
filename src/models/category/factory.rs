use laravel::model::{Faker, IntoCreate, create, factory};

use super::{Category, CategoryTranslation};
use crate::config::website_locales::WebsiteLocales;

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            sort: Some(fake.number(0..=9)),
            is_active: true,
            translation: CategoryTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
                slug: fake.unique().slug(),
                description: Some(fake.paragraph()),
            },
        })
    }
}

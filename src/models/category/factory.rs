use laravel::model::{Faker, IntoCreate, create, factory};

use super::{Category, CategoryTranslation};
use crate::config::website_locales::WebsiteLocales;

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

use laravel::model::{Faker, IntoCreate, create, factory};

use super::{Product, ProductTranslation};
use crate::config::website_locales::WebsiteLocales;

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            code: Some(fake.unique().number(10_000..=99_999).to_string()),
            sort: Some(fake.number(1..=10)),
            is_active: true,
            translation: ProductTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
                slug: fake.unique().slug(),
                description: Some(fake.sentence()),
            },
        })
    }
}

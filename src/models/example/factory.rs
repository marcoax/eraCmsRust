use laravel::model::{Faker, IntoCreate, create, factory};

use super::{Example, ExampleTranslation};
use crate::config::website_locales::WebsiteLocales;

#[factory(Example)]
pub struct ExampleFactory;

impl ExampleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Example> {
        create!(Example {
            translation: ExampleTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
                slug: fake.unique().slug(),
            },
        })
    }
}

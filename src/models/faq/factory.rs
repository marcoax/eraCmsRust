use laravel::model::{Faker, IntoCreate, create, factory};

use super::{Faq, FaqTranslation};
use crate::config::website_locales::WebsiteLocales;

#[factory(Faq)]
pub struct FaqFactory;

impl FaqFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Faq> {
        create!(Faq {
            sort: Some(fake.number(1..=10)),
            is_active: true,
            translation: FaqTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
                description: Some(fake.paragraph()),
            },
        })
    }
}

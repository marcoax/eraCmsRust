use laravel::model::{Faker, IntoCreate, create, factory};

use super::{Domain, DomainTranslation};
use crate::config::website_locales::WebsiteLocales;

#[factory(Domain)]
pub struct DomainFactory;

impl DomainFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Domain> {
        create!(Domain {
            domain: fake.word(),
            value: fake.word(),
            translation: DomainTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
            },
        })
    }
}

use laravel::model::{Faker, IntoCreate, create, factory};

use super::{Metric, MetricTranslation};
use crate::config::website_locales::WebsiteLocales;

#[factory(Metric)]
pub struct MetricFactory;

impl MetricFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Metric> {
        create!(Metric {
            value: fake.number(10..=1000),
            translation: MetricTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
            },
        })
    }
}

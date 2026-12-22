use laravel::model::{Faker, IntoCreate, create, factory};
use laravel::time::ToSpan;

use super::{News, NewsTranslation};
use crate::config::website_locales::WebsiteLocales;

#[factory(News)]
pub struct NewsFactory;

impl NewsFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<News> {
        create!(News {
            published_at: Some(fake.past_date(365.days())),
            sort: Some(fake.number(0..=9)),
            is_active: true,
            translation: NewsTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
                slug: fake.unique().slug(),
                description: Some(fake.paragraph()),
            },
        })
    }
}

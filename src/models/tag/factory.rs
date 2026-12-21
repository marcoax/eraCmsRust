use laravel::model::{Faker, IntoCreate, create, factory};
use laravel::str::Str;

use super::{Tag, TagTranslation};
use crate::config::website_locales::WebsiteLocales;

#[factory(Tag)]
pub struct TagFactory;

impl TagFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Tag> {
        let title = fake.sentence();
        create!(Tag {
            slug: Some(title.ascii().slug()),
            translation: TagTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: title,
            },
        })
    }
}

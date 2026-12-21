use laravel::model::{Faker, IntoCreate, create, factory};

use super::{Widget, WidgetTranslation};
use crate::config::website_locales::WebsiteLocales;

#[factory(Widget)]
pub struct WidgetFactory;

impl WidgetFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Widget> {
        create!(Widget {
            code: Some(fake.unique().word()),
            is_active: fake.boolean(50),
            sort: Some(fake.number(0..=9)),
            translation: WidgetTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
                subtitle: Some(fake.sentence()),
                description: Some(fake.paragraph()),
            },
        })
    }
}

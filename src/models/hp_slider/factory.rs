use laravel::model::{Faker, IntoCreate, create, factory};

use super::{HpSlider, HpSliderTranslation};
use crate::config::website_locales::WebsiteLocales;

#[factory(HpSlider)]
pub struct HpSliderFactory;

impl HpSliderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<HpSlider> {
        create!(HpSlider {
            sort: Some(10),
            is_active: true,
            translation: HpSliderTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
                description: Some(fake.sentence()),
                link: Some("https://example.test/slide".to_owned()),
                btn_title: Some("Link title".to_owned()),
            },
        })
    }
}

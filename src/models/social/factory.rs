use laravel::model::{Faker, IntoCreate, create, factory};

use super::Social;

#[factory(Social)]
pub struct SocialFactory;

impl SocialFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Social> {
        create!(Social {
            title: fake.word(),
            icon: Some("facebook".to_owned()),
            link: Some("https://example.test/social".to_owned())
        })
    }
}

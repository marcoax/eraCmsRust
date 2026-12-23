use laravel::model::{Faker, IntoCreate, create, factory};

use super::{Project, ProjectTranslation};
use crate::config::website_locales::WebsiteLocales;

#[factory(Project)]
pub struct ProjectFactory;

impl ProjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Project> {
        create!(Project {
            sort: Some(fake.number(0..=9)),
            is_active: true,
            translation: ProjectTranslation {
                locale: &laravel::config().section::<WebsiteLocales>().primary,
                title: fake.sentence(),
                slug: fake.unique().slug(),
                subtitle: Some(fake.sentence()),
                description: Some(fake.paragraph()),
            },
        })
    }
}

use laravel::model::{Faker, IntoCreate, create, factory};

use super::Setting;

#[factory(Setting)]
pub struct SettingFactory;

impl SettingFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Setting> {
        create!(Setting {
            domain: fake.word(),
            key: fake.unique().slug(),
            value: fake.word(),
            description: fake.sentence()
        })
    }
}

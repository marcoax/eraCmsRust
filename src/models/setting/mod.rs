use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

mod list;

#[model]
pub struct Setting {
    pub id: u64,
    pub domain: String,
    pub key: String,
    pub value: Option<String>,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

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

use laravel::model::{Faker, IntoCreate, create, factory};

use super::Role;

#[factory(Role)]
pub struct RoleFactory;

impl RoleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Role> {
        create!(Role {
            name: fake.unique().slug(),
            display_name: fake.word(),
            level: fake.number(1..=10),
        })
    }
}

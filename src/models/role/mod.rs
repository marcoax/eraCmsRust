use laravel::db::Builder;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

mod list;

#[model]
pub struct Role {
    pub id: u64,
    pub name: String,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub level: Option<i32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Role {
    /// The role that may do everything. Its row is inserted by the migration that creates `roles`.
    pub const SU: &str = "su";

    pub fn su() -> Builder<Role> {
        Role::query().filter(Role::name.eq(Role::SU))
    }

    pub fn is_su(&self) -> bool {
        self.name == Role::SU
    }
}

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

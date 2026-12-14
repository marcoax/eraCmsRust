use laravel::db::Builder;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};

mod form;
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

#[laravel::input(fills = Role)]
#[derive(Debug, Default, Clone)]
pub struct RoleInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(255))]
    pub display_name: String,
    #[validate(max_length(255))]
    pub description: Option<String>,
    #[validate(required)]
    pub level: Option<i32>,
}

impl ValidatesRequest for RoleInput {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let unique = Rule::unique(Role::name);
        let unique = match request.route("role").and_then(|id| id.parse::<u64>().ok()) {
            Some(id) => unique.ignore(id),
            None => unique,
        };

        Ok(rules.field("name", [unique]))
    }
}

use laravel::db::Builder;
use laravel::errors::Status;
use laravel::model::{Changes, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::admin_fields::{IntegerField, RequiredTextField, TextRules, serialize_optional};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, Sometimes, ValidatesRequest};
use serde::Serialize;

mod builder;
mod form;
mod list;

pub use builder::RoleBuilder;

pub(crate) const DISPLAY_NAME: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.displayNameRequired",
};

pub(crate) const LEVEL: IntegerField = IntegerField {
    invalid_message: "list.levelInvalid",
    max: None,
    min: Some(1),
    required: true,
};

#[model(hooks)]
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
    /// The role that may do everything. The `roles` seeder creates it with the other built-in roles.
    pub const SU: &str = "su";

    /// The standard role of operators without superuser access.
    pub const ADMIN: &str = "admin";

    /// The role of operators who edit the Pages only.
    pub const USER: &str = "user";

    /// The lowest built-in role, capitalized as in eraCms PHP.
    pub const GUEST: &str = "Guest";

    pub fn su() -> Builder<Role> {
        Role::query().filter(Role::name.eq(Role::SU))
    }

    pub fn is_su(&self) -> bool {
        self.name == Role::SU
    }
}

#[derive(Debug, thiserror::Error, Status)]
#[error("The su role cannot be deleted.")]
#[status(403)]
pub struct SuRoleProtected;

// Renaming or deleting the seeded role would remove all superusers at once.
impl Hooks for Role {
    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        laravel::abort_if(
            changes.has(Role::name) && changes.old(Role::name) == Role::SU && !self.is_su(),
            403,
        )
    }

    async fn deleting(&self) -> laravel::Result<()> {
        if self.is_su() {
            return Err(SuRoleProtected.into());
        }

        Ok(())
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
#[derive(Debug, Default, Clone, Serialize)]
pub struct RoleInput {
    pub name: String,
    pub display_name: String,
    #[validate(max_length(255))]
    #[serde(serialize_with = "serialize_optional")]
    pub description: Sometimes<Option<String>>,
    pub level: Option<i32>,
}

pub(crate) struct RoleName;

impl crate::admin_fields::Field for RoleName {
    type Output = String;

    async fn parse(&self, field: &str, value: serde_json::Value, id: u64) -> laravel::Result<String> {
        let name = crate::admin_fields::text_value(field, value)?.unwrap_or_default();
        let input = serde_json::Map::from_iter([(field.to_owned(), serde_json::json!(name))]);
        Rules::new().field(field, name_rules(Some(id))).validate(&input).await?;
        Ok(name)
    }
}

fn name_rules(current_id: Option<u64>) -> [Rule; 3] {
    [
        Rule::required().message("list.nameRequired"),
        Rule::max_length(255),
        Rule::unique(Role::name)
            .ignore(current_id)
            .message("list.nameTaken")
            .into(),
    ]
}

impl ValidatesRequest for RoleInput {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let current_id = request.route("role").and_then(|id| id.parse().ok());
        Ok(rules
            .field("name", name_rules(current_id))
            .field("display_name", DISPLAY_NAME.rules())
            .field("level", LEVEL.rules()))
    }
}

impl From<&Role> for RoleInput {
    fn from(role: &Role) -> Self {
        Self {
            name: role.name.clone(),
            display_name: role.display_name.clone().unwrap_or_default(),
            level: role.level,
            description: Sometimes::Present(role.description.clone()),
        }
    }
}

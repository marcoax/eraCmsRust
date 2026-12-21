use laravel::db::Builder;
use laravel::errors::Status;
use laravel::model::{Changes, Hooks, model};
use laravel::time::Timestamp;

mod builder;
mod factory;
mod fields;
mod form;
mod input;
mod list;

pub use builder::RoleBuilder;
pub use factory::RoleFactory;
pub(crate) use fields::{DISPLAY_NAME, LEVEL, NAME};
pub use input::RoleInput;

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

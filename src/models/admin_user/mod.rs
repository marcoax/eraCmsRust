use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::Role;

mod acl;
mod auth;
mod builder;
mod factory;
mod fields;
mod form;
mod hooks;
mod input;
mod list;
pub(crate) mod password_reset;
mod presenter;
mod protection;
mod roles;

pub use builder::AdminUserBuilder;
pub use factory::AdminUserFactory;
pub use input::AdminUserInput;

#[model(hooks)]
#[derive(Authenticatable)]
pub struct AdminUser {
    pub id: u64,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub is_active: bool,
    #[default]
    pub locale: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub roles: BelongsToMany<Role>,
}

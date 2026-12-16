use laravel::db::Builder;

use super::Role;
use crate::models::AdminUser;

pub trait RoleBuilder {
    fn assignable_by(self, admin: &AdminUser) -> Self;
}

impl RoleBuilder for Builder<Role> {
    fn assignable_by(self, admin: &AdminUser) -> Self {
        if admin.is_su() {
            return self;
        }

        self.filter(Role::name.ne(Role::SU))
    }
}

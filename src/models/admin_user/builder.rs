use laravel::db::{self, Builder};
use laravel::model::Column;

use super::AdminUser;
use crate::models::HasActiveStatus;

impl HasActiveStatus for AdminUser {
    fn active_column() -> Column<Self, bool> {
        Self::is_active
    }
}

pub trait AdminUserBuilder {
    /// Matches the email however it is typed or stored: rows written without the hooks are not normalized.
    fn by_email(self, email: &str) -> Self;

    fn with_roles(self) -> Self;
}

impl AdminUserBuilder for Builder<AdminUser> {
    fn by_email(self, email: &str) -> Self {
        let email = AdminUser::normalize_email(email);
        self.filter(db::raw!("lower(trim(email)) = {email}"))
    }

    fn with_roles(self) -> Self {
        self.with(AdminUser::roles)
    }
}

use super::AdminUser;
use crate::models::{Role, RoleBuilder};

/// Everything here needs the roles loaded, like `has_role`.
impl AdminUser {
    pub fn is_su(&self) -> bool {
        self.has_role(&[Role::SU])
    }

    /// Whether the form offers and saves roles.
    pub(crate) fn can_assign_roles(&self) -> bool {
        self.has_role(&[Role::SU, Role::ADMIN])
    }

    /// Whether every one of the role `ids` exists and may be given by this Admin User.
    pub(super) async fn may_give_roles(&self, ids: &[u64]) -> laravel::Result<bool> {
        let mut ids = ids.to_vec();
        ids.sort_unstable();
        ids.dedup();
        let assignable = Role::query()
            .filter(Role::id.is_in(&ids))
            .assignable_by(self)
            .count()
            .await?;
        Ok(assignable as usize == ids.len())
    }

    /// Whether `impersonator` may start to impersonate this Admin User. The caller first asks
    /// `ListSection::can_impersonate`. Both Admin Users need their roles loaded: a target without them
    /// is not seen as `su`.
    pub fn may_be_impersonated_by(&self, impersonator: &AdminUser, impersonating: bool) -> bool {
        !impersonating && impersonator.is_su() && impersonator.id != self.id && self.is_active && !self.is_su()
    }
}

use laravel::model::{Changes, Hooks};

use super::{Role, SuRoleProtected};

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

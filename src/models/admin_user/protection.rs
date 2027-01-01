use laravel::model::Relation;
use laravel::prelude::OrAbort;

use super::AdminUser;
use crate::admin_form::AdminSection;
use crate::admin_list::{SectionAccess, Sections};
use crate::http::guards::AdminSessionEnded;
use crate::models::{Role, StatusBuilder};

impl AdminUser {
    /// Locks the `su` role for a save that can give someone access to the admin, or for a deletion, then refuses an
    /// actor deactivated, deleted or given another password since the request was authenticated, or whose roles no
    /// longer allow `access` to the record `id`. Checked before the lock, a save that waited for it could still undo
    /// the change that ended their session or took their role away.
    ///
    /// Returns the `su` role and the actor as stored now: ask that one, not `self`, what they may do.
    ///
    /// The rows of the actor and of their roles are locked too: under REPEATABLE READ a plain read would still see the
    /// old password and roles, while a locking one makes PostgreSQL fail the transaction. Lock the `su` role first
    /// wherever more are locked.
    pub(super) async fn lock_su_and_authorize(
        &self,
        access: SectionAccess,
        id: Option<u64>,
    ) -> laravel::Result<(Role, Self)> {
        let su = Role::su().lock_for_update().first_or_fail().await?;
        let stored = Self::query()
            .active()
            .filter(Self::id.eq(self.id))
            .with(Self::roles.query(|roles| roles.lock_for_update()))
            .lock_for_update()
            .first()
            .await?
            .filter(|stored| stored.password == self.password)
            .ok_or(AdminSessionEnded)?;
        let section = laravel::resolve::<Sections>()
            .await?
            .find(Self::SECTION)
            .or_abort(404)?;
        section.authorize(&stored, access, id)?;
        Ok((su, stored))
    }

    pub(super) async fn ensure_other_su(&self, su_id: u64) -> laravel::Result<()> {
        laravel::abort_if(Self::holds_every_active_su(&[self.id], su_id).await?, 403)
    }

    /// Whether deleting or deactivating all of `ids` takes the last active superuser away. Ask it in the transaction
    /// that then changes them.
    pub(crate) async fn removing_leaves_no_su(ids: &[u64]) -> laravel::Result<bool> {
        // Serialize competing deletions and deactivations on the same role row.
        let su = Role::su().lock_for_update().first_or_fail().await?;
        Self::holds_every_active_su(ids, su.id).await
    }

    async fn holds_every_active_su(ids: &[u64], su_id: u64) -> laravel::Result<bool> {
        let active = || Self::query().active().has_where(Self::roles, Role::id.eq(su_id));
        Ok(active().filter(Self::id.is_in(ids)).exists().await?
            && !active().filter(Self::id.is_not_in(ids)).exists().await?)
    }
}

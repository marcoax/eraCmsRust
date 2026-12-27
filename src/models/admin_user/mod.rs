use laravel::auth::{Authenticatable, RememberToken};
use laravel::db::{self, Builder};
use laravel::hash::{self, PasswordHash};
use laravel::model::{BelongsToMany, Changes, Draft, Hooks, Relation, model};
use laravel::prelude::OrAbort;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;

use crate::admin_form::AdminSection;
use crate::admin_list::{SectionAccess, Sections};
use crate::http::guards::AdminSessionEnded;
use crate::models::{Role, RoleBuilder, StatusBuilder};

mod builder;
mod factory;
mod fields;
mod form;
mod input;
mod list;
pub(crate) mod password_reset;
mod presenter;

pub use factory::AdminUserFactory;
pub use input::AdminUserInput;

/// The Admin Locales: the languages the admin interface has a Label catalog for, with the name each is offered under.
const ADMIN_LOCALES: [(&str, &str); 2] = [("en", "English"), ("it", "Italiano")];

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

/// The error of a save that lost the email to another one after the form rules found it free.
fn reject_taken_email(error: laravel::Error) -> laravel::Error {
    if !db::is_unique_violation(&error) {
        return error;
    }

    InvalidInput::new().with("email", "list.emailTaken").into()
}

impl AdminUser {
    /// The name of a language the admin interface speaks, as the PHP `admin_lang` Domain.
    pub fn locale_name(locale: &str) -> Option<&'static str> {
        ADMIN_LOCALES
            .iter()
            .find_map(|(code, name)| (*code == locale).then_some(*name))
    }

    /// The language to show the admin interface in: English when the stored one has no Label catalog.
    pub fn admin_locale(&self) -> &'static str {
        ADMIN_LOCALES
            .iter()
            .find_map(|(code, _)| (*code == self.locale).then_some(*code))
            .unwrap_or("en")
    }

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
    async fn lock_su_and_authorize(&self, access: SectionAccess, id: Option<u64>) -> laravel::Result<(Role, Self)> {
        let su = Role::su().lock_for_update().first_or_fail().await?;
        let stored = Self::active()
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

    async fn ensure_other_su(&self, su_id: u64) -> laravel::Result<()> {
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
        let active = || Self::active().has_where(Self::roles, Role::id.eq(su_id));
        Ok(active().filter(Self::id.is_in(ids)).exists().await?
            && !active().filter(Self::id.is_not_in(ids)).exists().await?)
    }

    pub fn active() -> Builder<AdminUser> {
        AdminUser::query().active()
    }

    pub fn with_roles() -> Builder<AdminUser> {
        AdminUser::query().with(AdminUser::roles)
    }

    /// Whether `impersonator` may start to impersonate this Admin User: asked by the list for each row and by the
    /// start request, both after `ListSection::can_impersonate`. Read with the roles of both loaded, like `is_su`.
    pub fn may_be_impersonated_by(&self, impersonator: &AdminUser, impersonating: bool) -> bool {
        !impersonating && impersonator.is_su() && impersonator.id != self.id && self.is_active && !self.is_su()
    }

    /// Reads the loaded roles without querying, so it can be asked where no query is possible.
    ///
    /// An Admin User read without its roles is never `su`: read it through `AdminUser::with_roles`.
    pub fn is_su(&self) -> bool {
        self.roles
            .try_loaded()
            .is_some_and(|roles| roles.iter().any(Role::is_su))
    }

    /// Whether the Admin User holds any of `names`, as PHP `hasRole` given a list; read like `is_su`.
    pub fn has_role(&self, names: &[&str]) -> bool {
        self.roles
            .try_loaded()
            .is_some_and(|roles| roles.iter().any(|role| names.contains(&role.name.as_str())))
    }

    /// Whether the form offers and saves roles, as the negation of PHP `AdminAcl::hideEditRole`.
    pub(crate) fn can_assign_roles(&self) -> bool {
        self.has_role(&[Role::SU, Role::ADMIN])
    }

    /// Whether every one of the role `ids` exists and may be given by this Admin User; read like `is_su`.
    async fn may_give_roles(&self, ids: &[u64]) -> laravel::Result<bool> {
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

    pub fn normalize_email(email: &str) -> String {
        email.trim().to_lowercase()
    }

    /// The active Admin User the email and password belong to, without its roles.
    ///
    /// A missing email does the same database work and takes as long as a wrong password,
    /// so the time to fail doesn't reveal which emails exist.
    /// The stored email is normalized in the query too, for rows written without the hooks.
    pub async fn find_by_credentials(email: &str, password: &str) -> laravel::Result<Option<AdminUser>> {
        let Some(admin_user) = AdminUser::find_active_by_email(email).await? else {
            hash::make(password).await?;
            return Ok(None);
        };

        Ok(hash::check(password, &admin_user.password).await.then_some(admin_user))
    }

    /// The active Admin User with that email, however it is typed or stored, without its roles.
    pub async fn find_active_by_email(email: &str) -> laravel::Result<Option<AdminUser>> {
        let email = AdminUser::normalize_email(email);
        AdminUser::active()
            // A replica could still hold the old password, or an account since deactivated.
            .use_write_connection()
            .filter(db::raw!("lower(trim(email)) = {email}"))
            .first()
            .await
    }
}

/// Email normalization happens here, on every create and update of an Admin User.
///
/// Writes that skip hooks (`insert`, `upsert`, `update!` on a query) would save the email as it is.
impl Hooks for AdminUser {
    async fn creating(admin_user: &mut Draft<Self>) -> laravel::Result<()> {
        if let Some(email) = admin_user
            .get(AdminUser::email)
            .map(|email| AdminUser::normalize_email(email))
        {
            admin_user.set(AdminUser::email, email);
        }

        Ok(())
    }

    async fn updating(&mut self, _changes: &Changes<Self>) -> laravel::Result<()> {
        self.email = AdminUser::normalize_email(&self.email);

        Ok(())
    }
}

use laravel::db::Builder;
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Changes, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Role;

#[model(hooks)]
pub struct AdminUser {
    pub id: u64,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<String>,
    #[default]
    pub is_active: bool,
    #[default]
    pub locale: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub roles: BelongsToMany<Role>,
}

impl AdminUser {
    pub fn with_roles() -> Builder<AdminUser> {
        AdminUser::query().with(AdminUser::roles)
    }

    /// Reads the loaded roles without querying, so it can be asked where no query is possible.
    ///
    /// Panics on an Admin User read without its roles: read it through `AdminUser::with_roles`.
    pub fn is_su(&self) -> bool {
        self.roles.iter().any(Role::is_su)
    }

    /// The form every Admin User email is saved and looked up in: lowercase, without surrounding spaces.
    pub fn normalize_email(email: &str) -> String {
        email.trim().to_lowercase()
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

#[factory(AdminUser)]
pub struct AdminUserFactory;

impl AdminUserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AdminUser> {
        create!(AdminUser {
            first_name: fake.first_name(),
            last_name: fake.last_name(),
            email: fake.unique().email(),
            password: "password",
        })
    }

    pub fn su(self) -> Self {
        self.after_creating(|admin_user| async move {
            let su = Role::su().first_or_fail().await?;

            admin_user.roles().attach(&su).await?;

            Ok(())
        })
    }
}

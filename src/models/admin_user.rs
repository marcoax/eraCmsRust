use laravel::auth::{Authenticatable, RememberToken};
use laravel::db::{self, Builder};
use laravel::hash::{self, PasswordHash};
use laravel::model::{BelongsToMany, Changes, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Role;

mod list;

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

impl AdminUser {
    pub fn active() -> Builder<AdminUser> {
        AdminUser::query().filter(AdminUser::is_active.eq(true))
    }

    pub fn with_roles() -> Builder<AdminUser> {
        AdminUser::query().with(AdminUser::roles)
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

    pub fn normalize_email(email: &str) -> String {
        email.trim().to_lowercase()
    }

    /// The active Admin User the email and password belong to, without its roles.
    ///
    /// A missing email does the same database work and takes as long as a wrong password,
    /// so the time to fail doesn't reveal which emails exist.
    /// The stored email is normalized in the query too, for rows written without the hooks.
    pub async fn find_by_credentials(email: &str, password: &str) -> laravel::Result<Option<AdminUser>> {
        let email = AdminUser::normalize_email(email);
        let admin_user = AdminUser::active()
            .filter(db::raw!("lower(trim(email)) = {email}"))
            .first()
            .await?;
        let Some(admin_user) = admin_user else {
            hash::make(password).await?;
            return Ok(None);
        };

        Ok(hash::check(password, &admin_user.password).await.then_some(admin_user))
    }

    pub fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }

    pub fn initials(&self) -> String {
        [&self.first_name, &self.last_name]
            .iter()
            .filter_map(|name| name.chars().next())
            .flat_map(char::to_uppercase)
            .collect()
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

    pub fn inactive(self) -> Self {
        self.state(|admin_user, _| admin_user.is_active(false))
    }

    pub fn su(self) -> Self {
        self.role(Role::SU)
    }

    /// Gives the role `name`, creating it if missing: only `su` is inserted by the migrations.
    pub fn role(self, name: &'static str) -> Self {
        self.after_creating(move |admin_user| async move {
            let role = Role::first_or_create(
                Role::name.eq(name),
                create!(Role {
                    name,
                    display_name: None,
                    description: None,
                    level: None
                }),
            )
            .await?;

            admin_user.roles().attach(&role).await?;

            Ok(())
        })
    }
}

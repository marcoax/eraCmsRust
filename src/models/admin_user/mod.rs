use laravel::auth::{Authenticatable, RememberToken};
use laravel::db::{self, Builder};
use laravel::hash::{self, Password, PasswordHash};
use laravel::http::Request;
use laravel::model::{BelongsToMany, Changes, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::prelude::DatabaseRules;
use laravel::time::Timestamp;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde::Serialize;
use serde_json::json;

use crate::admin_fields::TextField;
use crate::models::Role;

mod form;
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

#[laravel::input]
#[derive(Default, Serialize)]
pub struct AdminUserInput {
    pub first_name: String,
    pub last_name: String,
    pub role: Vec<u64>,
    pub email: String,
    pub locale: String,
    #[serde(skip_serializing)]
    #[validate(password, confirmed)]
    pub password: Option<Password>,
    #[serde(skip_serializing)]
    pub password_confirmation: Option<Password>,
    pub is_active: bool,
}

impl From<&AdminUser> for AdminUserInput {
    fn from(user: &AdminUser) -> Self {
        Self {
            first_name: user.first_name.clone(),
            last_name: user.last_name.clone(),
            role: Vec::new(),
            email: user.email.clone(),
            locale: user.locale.clone(),
            password: None,
            password_confirmation: None,
            is_active: user.is_active,
        }
    }
}

impl ValidatesRequest for AdminUserInput {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(true)
    }

    async fn rules(&self, _: &Request, rules: Rules) -> laravel::Result<Rules> {
        Ok(rules.field("first_name", NAME.rules()).field("last_name", NAME.rules()))
    }
}

const NAME: TextField = TextField {
    required: true,
    max_length: Some(255),
};

impl AdminUser {
    async fn validated_email(value: &str, id: Option<u64>) -> laravel::Result<String> {
        let email = Self::normalize_email(value);
        let input = serde_json::Map::from_iter([("email".to_owned(), json!(email))]);
        Rules::new()
            .field(
                "email",
                [
                    Rule::required().message("list.emailInvalid"),
                    Rule::email().message("list.emailInvalid"),
                    Rule::max_length(255),
                    Rule::unique(Self::email).ignore(id).message("list.emailTaken").into(),
                ],
            )
            .validate(&input)
            .await?;
        Ok(email)
    }

    async fn ensure_removable(&self) -> laravel::Result<()> {
        // Serialize competing deletions and deactivations on the same role row.
        let su = Role::su().lock_for_update().first_or_fail().await?;
        self.ensure_other_su(su.id).await
    }

    async fn ensure_other_su(&self, su_id: u64) -> laravel::Result<()> {
        let active = || Self::active().has_where(Self::roles, Role::id.eq(su_id));
        if active().filter(Self::id.eq(self.id)).exists().await?
            && !active().filter(Self::id.ne(self.id)).exists().await?
        {
            laravel::abort!(403);
        }
        Ok(())
    }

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

    /// Gives the role `name`, creating it if missing.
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

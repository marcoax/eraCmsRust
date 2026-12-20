use laravel::auth::{Authenticatable, RememberToken};
use laravel::db::{self, Builder};
use laravel::hash::{self, Password, PasswordHash};
use laravel::http::Request;
use laravel::model::{BelongsToMany, Changes, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::prelude::{DatabaseRules, OrAbort};
use laravel::time::Timestamp;
use laravel::validation::{Field, InvalidInput, Rule, RuleError, Rules, ValidatesRequest, ValidationRule};
use serde::Serialize;
use serde_json::json;

use crate::admin_fields::{RequiredTextField, TextRules};
use crate::admin_form::AdminSection;
use crate::field_spec::FieldSpec;
use crate::models::{Role, RoleBuilder};

mod form;
mod list;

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

/// The roles are declared as a required relation only the Admin Users who may assign roles read and write: the options
/// are loaded when the form opens, never to resolve the key.
fn field_spec() -> FieldSpec {
    FieldSpec::new(<AdminUser as AdminSection>::SECTION)
        .add_relation("role", true)
        .readable_by(AdminUser::can_assign_roles)
        .writable_by(AdminUser::can_assign_roles)
}

/// The required texts are `Option` so that a blank one reaches `rules`: a field that cannot be read stops them, and the
/// form would show only part of its errors.
#[laravel::input]
#[derive(Default, Serialize)]
pub struct AdminUserInput {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    #[serde(default)]
    pub role: Vec<u64>,
    #[transform(lowercase)]
    pub email: Option<String>,
    pub locale: Option<String>,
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
            first_name: Some(user.first_name.clone()),
            last_name: Some(user.last_name.clone()),
            role: Vec::new(),
            email: Some(user.email.clone()),
            locale: Some(user.locale.clone()),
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

    /// Every rule of the form runs here, so a refused save shows all its errors together, as eraCms PHP
    /// `AdminFormRequest`.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let actor = request.user::<AdminUser>().await?.or_abort(403)?;
        let current_id: Option<u64> = request.route("admin_user").and_then(|id| id.parse().ok());
        let assigns_roles = field_spec().can_write("role", &actor);
        let rules = rules
            .field("first_name", FIRST_NAME.rules())
            .field("last_name", LAST_NAME.rules())
            .field("email", email_rules(current_id))
            .field(
                "locale",
                (
                    Rule::required().message("form.invalidLocale"),
                    Rule::one_of(ADMIN_LOCALES.map(|(code, _)| code)).message("form.invalidLocale"),
                ),
            );
        // An edit by who may not assign roles ignores the submitted ones: `save_form` keeps those stored.
        let rules = if current_id.is_some() && !assigns_roles {
            rules
        } else {
            rules.field(
                "role",
                [
                    Rule::required().message("form.invalidRoles"),
                    Rule::custom(AssignableRoles {
                        chosen: self.role.clone(),
                        actor,
                    }),
                ],
            )
        };
        Ok(match current_id {
            Some(_) => rules,
            None => rules.field("password", [Rule::required().message("form.passwordRequired")]),
        })
    }
}

fn email_rules(current_id: Option<u64>) -> [Rule; 4] {
    [
        Rule::required().message("list.emailInvalid"),
        Rule::email().message("list.emailInvalid"),
        Rule::max_length(255),
        Rule::unique(AdminUser::email)
            .ignore(current_id)
            .message("list.emailTaken")
            .into(),
    ]
}

/// The error of a save that lost the email to another one after `email_rules` found it free.
fn reject_taken_email(error: laravel::Error) -> laravel::Error {
    if !db::is_unique_violation(&error) {
        return error;
    }

    InvalidInput::new().with("email", "list.emailTaken").into()
}

/// Passes when every chosen role exists and may be given by the Admin User who saves.
struct AssignableRoles {
    chosen: Vec<u64>,
    actor: AdminUser,
}

impl ValidationRule for AssignableRoles {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let mut chosen = self.chosen.clone();
        chosen.sort_unstable();
        chosen.dedup();
        let assignable = Role::query()
            .filter(Role::id.is_in(&chosen))
            .assignable_by(&self.actor)
            .count()
            .await?;
        if assignable as usize == chosen.len() {
            Ok(())
        } else {
            Err(field.reject("form.invalidRoles"))
        }
    }
}

pub(crate) const FIRST_NAME: RequiredTextField = RequiredTextField {
    max_length: Some(255),
    required_message: "list.firstNameRequired",
    unique: None,
};
pub(crate) const LAST_NAME: RequiredTextField = RequiredTextField {
    required_message: "list.lastNameRequired",
    ..FIRST_NAME
};

pub(crate) struct Email;

impl crate::admin_fields::Field for Email {
    type Output = String;

    async fn parse(&self, field: &str, value: serde_json::Value, id: u64) -> laravel::Result<String> {
        let email = crate::admin_fields::text_value(field, value)?.unwrap_or_default();
        AdminUser::validated_email(&email, Some(id)).await
    }
}

impl AdminUser {
    /// The language to show the admin interface in: English when the stored one has no Label catalog.
    pub fn admin_locale(&self) -> &'static str {
        ADMIN_LOCALES
            .iter()
            .find_map(|(code, _)| (*code == self.locale).then_some(*code))
            .unwrap_or("en")
    }

    async fn validated_email(value: &str, id: Option<u64>) -> laravel::Result<String> {
        let email = Self::normalize_email(value);
        let input = serde_json::Map::from_iter([("email".to_owned(), json!(email))]);
        Rules::new().field("email", email_rules(id)).validate(&input).await?;
        Ok(email)
    }

    async fn ensure_removable(&self) -> laravel::Result<()> {
        laravel::abort_if(Self::removing_leaves_no_su(&[self.id]).await?, 403)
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

    /// Whether the form offers and saves roles, as the negation of PHP `AdminAcl::hideEditRole`.
    pub(crate) fn can_assign_roles(&self) -> bool {
        self.has_role(&[Role::SU, Role::ADMIN])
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
            // A replica could still hold the old password, or an account since deactivated.
            .use_write_connection()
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

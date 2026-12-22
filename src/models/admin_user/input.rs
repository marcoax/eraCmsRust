use laravel::hash::Password;
use laravel::http::Request;
use laravel::prelude::OrAbort;
use laravel::validation::{Field, Rule, RuleError, Rules, ValidatesRequest, ValidationRule};
use serde::Serialize;

use super::AdminUser;
use super::fields::{email_format, locale_rules};
use crate::admin_form::AdminSection;
use crate::models::{Role, RoleBuilder};

/// The required texts are `Option` so that a blank one reaches `rules`: a field that cannot be read stops them, and the
/// form would show only part of its errors.
#[laravel::input]
#[derive(Serialize)]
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

/// What Create shows.
impl Default for AdminUserInput {
    fn default() -> Self {
        Self {
            first_name: None,
            last_name: None,
            role: Vec::new(),
            email: None,
            locale: None,
            password: None,
            password_confirmation: None,
            is_active: AdminUser::field_spec().checkbox_default("is_active"),
        }
    }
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
        let spec = AdminUser::field_spec();
        let assigns_roles = spec.can_write("role", &actor);
        // The spec has neither an email format nor a list of allowed texts: the input adds them.
        let rules = spec
            .rules(rules.field("email", [email_format()]), current_id)
            .field("locale", locale_rules());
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

use laravel::db;
use laravel::hash::Password;
use laravel::http::Request;
use laravel::model::{Fill, create, update};
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};

use super::{AdminUser, AdminUserInput};
use crate::admin_form::{AdminForm, AdminFormProcessor, AdminSection, FieldKind, FormField, RelationOption};
use crate::admin_list::SectionAccess;
use crate::http::guards::AdminSession;
use crate::models::{Role, RoleBuilder};

impl AdminForm for AdminUser {
    type Input = AdminUserInput;

    async fn fields(record: Option<&Self>, actor: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let spec = Self::field_spec();
        let options = if spec.can_read("role", actor) {
            role_options(actor).await?
        } else {
            Vec::new()
        };
        let mut fields = spec.form_fields_with([("role", FieldKind::MultipleSelect { options })]);
        if record.is_none() {
            for password in fields
                .iter_mut()
                .filter(|field| matches!(field.kind, FieldKind::Password { .. }))
            {
                password.required = true;
            }
        }

        Ok(fields)
    }

    async fn extra_values(record: Option<&Self>) -> laravel::Result<Map<String, Value>> {
        let mut values = Map::new();
        if let Some(user) = record {
            let ids = user.roles().query().order_by(Role::id.asc()).pluck(Role::id).await?;
            values.insert("role".into(), json!(ids));
        }
        Ok(values)
    }
}

async fn role_options(actor: &AdminUser) -> laravel::Result<Vec<RelationOption<u64>>> {
    Ok(Role::query()
        .assignable_by(actor)
        .order_by(Role::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|role| RelationOption {
            value: role.id,
            label: role.display_name.unwrap_or(role.name),
        })
        .collect())
}

#[derive(Fill)]
#[fills(AdminUser)]
pub struct AdminUserValues {
    first_name: String,
    last_name: String,
    email: String,
    locale: String,
    is_active: bool,
    #[fill(skip)]
    password: Option<Password>,
    /// `None` keeps the stored roles.
    #[fill(skip)]
    roles: Option<Vec<u64>>,
}

impl AdminUserValues {
    /// Applies the rule of the form again, for an actor whose roles changed since it ran.
    async fn ensure_roles_given_by(&self, actor: &AdminUser) -> laravel::Result<()> {
        if let Some(roles) = &self.roles
            && !actor.may_give_roles(roles).await?
        {
            return Err(InvalidInput::new().with("role", "form.invalidRoles").into());
        }
        Ok(())
    }
}

impl AdminFormProcessor for AdminUser {
    type Prepared = AdminUserValues;

    async fn prepare(
        record: Option<&Self>,
        input: AdminUserInput,
        actor: &AdminUser,
    ) -> laravel::Result<AdminUserValues> {
        let assigns_roles = record.is_none() || Self::field_spec().can_write("role", actor);

        Ok(AdminUserValues {
            first_name: input.first_name.unwrap_or_default(),
            last_name: input.last_name.unwrap_or_default(),
            email: input.email.unwrap_or_default(),
            locale: input.locale.unwrap_or_default(),
            is_active: input.is_active,
            password: input.password,
            roles: assigns_roles.then_some(input.role),
        })
    }

    async fn insert(values: &AdminUserValues) -> laravel::Result<Self> {
        let password = values
            .password
            .as_ref()
            .ok_or_else(|| InvalidInput::new().with("password", "form.passwordRequired"))?;
        create!(AdminUser {
            password: password.as_ref(),
            ..values
        })
        .await
    }

    async fn change(&mut self, values: &AdminUserValues) -> laravel::Result<()> {
        update!(self { ..values }).await?;
        if let Some(password) = &values.password {
            update!(self {
                password: password.as_ref()
            })
            .await?;
        }
        Ok(())
    }

    async fn write_dependents(&self, values: &AdminUserValues) -> laravel::Result<()> {
        if let Some(roles) = &values.roles {
            self.roles().sync(roles).await?;
        }
        Ok(())
    }

    async fn create_record(input: AdminUserInput, actor: &AdminUser) -> laravel::Result<Self> {
        let save = Self::prepare_save(None, input, actor).await?;
        db::transaction(async |_| {
            let (_, actor) = actor.lock_su_and_authorize(SectionAccess::Store, None).await?;
            save.values.ensure_roles_given_by(&actor).await?;
            Self::write_new(&save).await
        })
        .await
        .map_err(reject_taken_email)
    }

    async fn update_record(self, input: AdminUserInput, actor: &AdminUser) -> laravel::Result<()> {
        self.save_form(input, actor).await.map(drop)
    }

    /// A new password ends the sessions opened with the old one, so whoever changes their own is logged in again here.
    async fn update_from_request(
        self,
        input: AdminUserInput,
        actor: &AdminUser,
        request: &Request,
    ) -> laravel::Result<()> {
        let changes_own_password = self.id == actor.id && input.password.is_some();
        let saved = self.save_form(input, actor).await?;
        if changes_own_password {
            AdminSession::stay_logged_in(request, &saved)?;
            AdminSession::stay_remembered(request, &saved).await?;
        }
        Ok(())
    }
}

impl AdminUser {
    /// Saves the edit form and returns the Admin User as stored, with the new password hash.
    async fn save_form(mut self, input: AdminUserInput, actor: &AdminUser) -> laravel::Result<Self> {
        let mut save = Self::prepare_save(Some(&self), input, actor).await?;
        db::transaction(async |_| {
            let (su, actor) = actor.lock_su_and_authorize(SectionAccess::Edit, Some(self.id)).await?;
            // Who lost the right to assign roles while waiting would otherwise give themselves back the submitted ones.
            if !Self::field_spec().can_write("role", &actor) {
                save.values.roles = None;
            }
            // The order the request follows before the lock: the rules of the form, then the target.
            save.values.ensure_roles_given_by(&actor).await?;
            Self::authorize_targets(&actor, &[self.id]).await?;
            let stays_su = save.values.roles.as_ref().is_some_and(|roles| roles.contains(&su.id));
            if !save.values.is_active || !stays_su {
                self.ensure_other_su(su.id).await?;
            }
            self.write_changes(&save).await
        })
        .await
        .map_err(reject_taken_email)?;
        Ok(self)
    }
}

/// The error of a save that lost the email to another one after the form rules found it free.
pub(super) fn reject_taken_email(error: laravel::Error) -> laravel::Error {
    if !db::is_unique_violation(&error) {
        return error;
    }

    InvalidInput::new().with("email", "list.emailTaken").into()
}

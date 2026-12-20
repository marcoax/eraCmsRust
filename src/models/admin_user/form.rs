use laravel::db;
use laravel::http::Request;
use laravel::model::{create, update};
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};

use super::{ADMIN_LOCALES, AdminUser, AdminUserInput, FIRST_NAME, LAST_NAME, reject_taken_email};
use crate::admin_form::{AdminForm, AdminSection, FieldKind, FormField, RelationOption};
use crate::config::password_policy::PasswordPolicy;
use crate::http::guards::{AdminSession, AdminSessionEnded};
use crate::models::{Role, RoleBuilder};

impl AdminForm for AdminUser {
    type Input = AdminUserInput;

    async fn fields(record: Option<&Self>, actor: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let spec = Self::field_spec();
        let locales = ADMIN_LOCALES
            .map(|(value, label)| RelationOption {
                value: value.to_owned(),
                label: label.to_owned(),
            })
            .to_vec();
        let password = |key, label, min_length| {
            let field = FormField::new(key, label, FieldKind::Password { min_length });
            if record.is_none() { field.required() } else { field }
        };
        let min_length = laravel::config().section::<PasswordPolicy>().required_length();
        let mut fields = vec![
            FormField::text("first_name", "column.firstName", FieldKind::Input, &FIRST_NAME).start_row(),
            FormField::text("last_name", "column.lastName", FieldKind::Input, &LAST_NAME).stop_row(),
            FormField::new("email", "column.email", FieldKind::Email).required(),
            FormField::new("locale", "form.locale", FieldKind::TextSelect { options: locales }).required(),
            password("password", "field.password", Some(min_length)),
            password("password_confirmation", "field.passwordConfirmation", None),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox),
        ];
        if spec.can_read("role", actor) {
            let options = Role::query()
                .assignable_by(actor)
                .order_by(Role::name.asc())
                .get()
                .await?
                .into_iter()
                .map(|role| RelationOption {
                    value: role.id,
                    label: role.display_name.unwrap_or(role.name),
                })
                .collect();
            fields.insert(2, spec.relation_field("role", FieldKind::MultipleSelect { options }));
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

    async fn create_record(input: AdminUserInput, actor: &AdminUser) -> laravel::Result<Self> {
        db::transaction(async |_| {
            actor.lock_su_while_logged_in().await?;
            let password = input
                .password
                .as_ref()
                .ok_or_else(|| InvalidInput::new().with("password", "form.passwordRequired"))?;
            let user = create!(AdminUser {
                first_name: input.first_name.unwrap_or_default(),
                last_name: input.last_name.unwrap_or_default(),
                email: input.email.unwrap_or_default(),
                locale: input.locale.unwrap_or_default(),
                is_active: input.is_active,
                password: password.as_ref(),
            })
            .await?;
            user.roles().sync(&input.role).await?;
            Ok(user)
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
            AdminSession::log_in(request, &saved)?;
        }
        Ok(())
    }
}

impl AdminUser {
    /// Saves the edit form and returns the Admin User as stored, with the new password hash.
    async fn save_form(mut self, input: AdminUserInput, actor: &AdminUser) -> laravel::Result<Self> {
        db::transaction(async |_| {
            // Recheck the target after acquiring the same lock as deactivation and deletion.
            let su = actor.lock_su_while_logged_in().await?;
            Self::authorize_targets(actor, &[self.id]).await?;
            if !input.is_active || !input.role.contains(&su.id) {
                self.ensure_other_su(su.id).await?;
            }
            update!(self {
                first_name: input.first_name.unwrap_or_default(),
                last_name: input.last_name.unwrap_or_default(),
                email: input.email.unwrap_or_default(),
                locale: input.locale.unwrap_or_default(),
                is_active: input.is_active,
            })
            .await?;
            if let Some(password) = input.password {
                update!(self {
                    password: password.as_ref()
                })
                .await?;
            }
            if Self::field_spec().can_write("role", actor) {
                self.roles().sync(&input.role).await?;
            }
            Ok(())
        })
        .await
        .map_err(reject_taken_email)?;
        Ok(self)
    }

    /// Locks the `su` role for a save that can give someone access to the admin, then refuses an actor deactivated,
    /// deleted or given another password since the request was authenticated. Checked before the lock, a save that
    /// waited for it could still undo the password change that ended their session.
    ///
    /// The actor's row is locked too: under REPEATABLE READ a plain read would still see the old password, while a
    /// locking one makes PostgreSQL fail the transaction. Lock the role first wherever both are locked.
    pub(super) async fn lock_su_while_logged_in(&self) -> laravel::Result<Role> {
        let su = Role::su().lock_for_update().first_or_fail().await?;
        let stored = Self::active()
            .filter(Self::id.eq(self.id))
            .lock_for_update()
            .first()
            .await?;
        if stored.is_none_or(|stored| stored.password != self.password) {
            return Err(AdminSessionEnded.into());
        }
        Ok(su)
    }
}

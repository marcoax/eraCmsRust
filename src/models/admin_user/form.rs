use laravel::db;
use laravel::http::Request;
use laravel::model::{create, update};
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};

use super::{AdminUser, AdminUserInput, reject_taken_email};
use crate::admin_form::{AdminForm, AdminSection, FieldKind, FormField, RelationOption};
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
}

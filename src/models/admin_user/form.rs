use laravel::db::{self, Condition};
use laravel::model::{create, update};
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};

use super::{AdminUser, AdminUserInput, FIRST_NAME, LAST_NAME, reject_taken_email};
use crate::admin_form::{AdminForm, AdminSection, FieldKind, FormField, RelationOption};
use crate::config::password_policy::PasswordPolicy;
use crate::models::{Domain, Role, RoleBuilder};

/// The languages an Admin User may choose, as eraCms PHP `RelationObject::locale`.
pub(super) fn admin_language() -> Condition {
    Domain::domain.eq("admin_lang") & Domain::is_active.eq(true)
}

impl AdminForm for AdminUser {
    type Input = AdminUserInput;

    async fn fields(record: Option<&Self>, actor: &AdminUser) -> laravel::Result<Vec<FormField>> {
        let roles = Role::query()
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
        let locales = Domain::query()
            .filter(admin_language())
            .with(Domain::translation)
            .order_by(Domain::sort.asc())
            .order_by(Domain::id.asc())
            .get()
            .await?
            .into_iter()
            .map(|domain| RelationOption {
                label: domain
                    .translation
                    .try_loaded()
                    .map(|t| t.title.clone())
                    .unwrap_or_else(|| domain.value.clone()),
                value: domain.value,
            })
            .collect();
        let password = |key, label, min_length| {
            let field = FormField::new(key, label, FieldKind::Password { min_length });
            if record.is_none() { field.required() } else { field }
        };
        let min_length = laravel::config().section::<PasswordPolicy>().required_length();
        Ok(vec![
            FormField::text("first_name", "column.firstName", FieldKind::Input, &FIRST_NAME).start_row(),
            FormField::text("last_name", "column.lastName", FieldKind::Input, &LAST_NAME).stop_row(),
            FormField::new("role", "field.role", FieldKind::MultipleSelect { options: roles }).required(),
            FormField::new("email", "column.email", FieldKind::Email).required(),
            FormField::new("locale", "form.locale", FieldKind::TextSelect { options: locales }).required(),
            password("password", "field.password", Some(min_length)),
            password("password_confirmation", "field.passwordConfirmation", None),
            FormField::new("is_active", "field.isActive", FieldKind::Checkbox),
        ])
    }

    async fn extra_values(record: Option<&Self>) -> laravel::Result<Map<String, Value>> {
        let mut values = Map::new();
        if let Some(user) = record {
            let ids = user.roles().query().order_by(Role::id.asc()).pluck(Role::id).await?;
            values.insert("role".into(), json!(ids));
        }
        Ok(values)
    }

    async fn create_record(input: AdminUserInput, _: &AdminUser) -> laravel::Result<Self> {
        db::transaction(async |_| {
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

    async fn update_record(mut self, input: AdminUserInput, actor: &AdminUser) -> laravel::Result<()> {
        db::transaction(async |_| {
            // Recheck the target after acquiring the same lock as deactivation and deletion.
            let su = Role::su().lock_for_update().first_or_fail().await?;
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
            self.roles().sync(&input.role).await?;
            Ok(())
        })
        .await
        .map_err(reject_taken_email)
    }
}

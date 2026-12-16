use laravel::db::{self, Builder};
use laravel::model::{create, update};
use laravel::validation::InvalidInput;
use serde_json::{Map, Value, json};

use super::{AdminUser, AdminUserInput, NAME};
use crate::admin_form::{AdminForm, AdminSection, FieldKind, FormField, RelationOption};
use crate::config::password_policy::PasswordPolicy;
use crate::models::{Domain, Role, RoleBuilder};

fn languages() -> Builder<Domain> {
    Domain::query()
        .filter(Domain::domain.eq("admin_lang"))
        .filter(Domain::is_active.eq(true))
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
        let locales = languages()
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
            FormField::new("id", "column.id", FieldKind::ReadOnly).saved_record_only(),
            FormField::text("first_name", "column.firstName", FieldKind::Input, &NAME).start_row(),
            FormField::text("last_name", "column.lastName", FieldKind::Input, &NAME).stop_row(),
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
            values.insert("id".into(), json!(user.id));
            values.insert("role".into(), json!(ids));
        }
        Ok(values)
    }

    async fn create_record(mut input: AdminUserInput, actor: &AdminUser) -> laravel::Result<Self> {
        db::transaction(async |_| {
            input.prepare(actor, None).await?;
            let password = input
                .password
                .as_ref()
                .ok_or_else(|| InvalidInput::new().with("password", "form.passwordRequired"))?;
            let user = create!(AdminUser {
                first_name: &input.first_name,
                last_name: &input.last_name,
                email: &input.email,
                locale: &input.locale,
                is_active: input.is_active,
                password: password.as_ref(),
            })
            .await?;
            user.roles().sync(&input.role).await?;
            Ok(user)
        })
        .await
    }

    async fn update_record(mut self, mut input: AdminUserInput, actor: &AdminUser) -> laravel::Result<()> {
        db::transaction(async |_| {
            // Recheck the target after acquiring the same lock as deactivation and deletion.
            let su = Role::su().lock_for_update().first_or_fail().await?;
            Self::authorize_targets(actor, &[self.id]).await?;
            input.prepare(actor, Some(self.id)).await?;
            if !input.is_active || !input.role.contains(&su.id) {
                self.ensure_other_su(su.id).await?;
            }
            update!(self {
                first_name: &input.first_name,
                last_name: &input.last_name,
                email: &input.email,
                locale: &input.locale,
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
    }
}

impl AdminUserInput {
    async fn prepare(&mut self, actor: &AdminUser, id: Option<u64>) -> laravel::Result<()> {
        self.email = AdminUser::validated_email(&self.email, id).await?;
        self.role.sort_unstable();
        self.role.dedup();
        if self.role.is_empty()
            || Role::query()
                .filter(Role::id.is_in(&self.role))
                .assignable_by(actor)
                .count()
                .await? as usize
                != self.role.len()
        {
            return Err(InvalidInput::new().with("role", "form.invalidRoles").into());
        }
        if self.locale.is_empty()
            || self.locale.chars().count() > 10
            || !languages().filter(Domain::value.eq(&self.locale)).exists().await?
        {
            return Err(InvalidInput::new().with("locale", "form.invalidLocale").into());
        }
        Ok(())
    }
}

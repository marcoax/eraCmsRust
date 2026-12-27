use laravel::db::{self, Builder};
use laravel::model::update;
use laravel::prelude::route;
use serde_json::{Value, json};

use super::fields::{Email, FIRST_NAME, LAST_NAME};
use super::{AdminUser, reject_taken_email};
use crate::admin_fields::BooleanField;
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AccessRefused, AdminList, CellSave, CellWriter, Column, ColumnKind, NoFilters, SectionAccess, cell_writer,
    created_at_column, id_column, is_active_column, list_columns, updated_at_column,
};
use crate::field_spec::FieldSpec;
use crate::http::handlers::admin::impersonations;
use crate::models::Role;

impl AdminSection for AdminUser {
    const SECTION: &'static str = "adminusers";
    const PAGE_TITLE: &'static str = "Admin";

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }

    fn title(&self) -> &str {
        &self.email
    }

    async fn delete_record(self, actor: &AdminUser) -> laravel::Result<()> {
        db::transaction(async |_| {
            let (su, actor) = actor
                .lock_su_and_authorize(SectionAccess::Delete, Some(self.id))
                .await?;
            Self::authorize_targets(&actor, &[self.id]).await?;
            self.ensure_other_su(su.id).await?;
            self.delete().await
        })
        .await
    }

    async fn authorize_targets(user: &AdminUser, ids: &[u64]) -> laravel::Result<()> {
        if !user.is_su()
            && Self::query()
                .filter(Self::id.is_in(ids))
                .has_where(Self::roles, Role::name.eq(Role::SU))
                .exists()
                .await?
        {
            return Err(AccessRefused::Forbidden.into());
        }
        Ok(())
    }

    /// The Profile, as eraCms PHP `AdminEditRole`.
    fn is_own_record(user: &AdminUser, id: u64) -> bool {
        user.id == id
    }
}

impl AdminList for AdminUser {
    type Filters = NoFilters;
    type Page = ();

    fn list_query(user: &AdminUser) -> Builder<Self> {
        let query = Self::with_roles();
        if user.is_su() {
            query
        } else {
            query.doesnt_have_where(Self::roles, Role::name.eq(Role::SU))
        }
    }

    fn impersonation_url(&self, impersonator: &AdminUser, impersonating: bool) -> laravel::Result<Option<String>> {
        self.may_be_impersonated_by(impersonator, impersonating)
            .then(|| route!(impersonations::store, self.id))
            .transpose()
    }

    fn cell(&self, key: &str, _: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "roles" => json!(
                self.roles
                    .iter()
                    .map(|role| role.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            "email" => json!(self.email),
            "first_name" => json!(self.first_name),
            "last_name" => json!(self.last_name),
            "is_active" => json!(self.is_active),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }
}

impl AdminUser {
    pub(crate) fn save_active(mut self, active: bool, actor: AdminUser) -> CellSave {
        Box::pin(async move {
            db::transaction(async |_| {
                let (su, actor) = actor
                    .lock_su_and_authorize(SectionAccess::ListEdit, Some(self.id))
                    .await?;
                Self::authorize_targets(&actor, &[self.id]).await?;
                if !active {
                    self.ensure_other_su(su.id).await?;
                }
                update!(self { is_active: active }).await?;
                Ok(())
            })
            .await
        })
    }

    pub(crate) fn save_email(mut self, email: String, _: AdminUser) -> CellSave {
        Box::pin(async move {
            update!(self { email: email }).await.map_err(reject_taken_email)?;
            Ok(())
        })
    }
}

list_columns!(
    AdminUser,
    id_column!(AdminUser).read_only(),
    Column::new("roles", "column.roles", ColumnKind::Relation).read_only(),
    Column::new("email", "column.email", ColumnKind::Editable)
        .orderable(|d| d.of(AdminUser::email))
        .writable(&CellWriter {
            target: "email",
            field: Email,
            save: AdminUser::save_email
        }),
    Column::new("first_name", "column.firstName", ColumnKind::Editable)
        .orderable(|d| d.of(AdminUser::first_name))
        .writable(&cell_writer!(AdminUser, first_name, FIRST_NAME)),
    Column::new("last_name", "column.lastName", ColumnKind::Editable)
        .orderable(|d| d.of(AdminUser::last_name))
        .writable(&cell_writer!(AdminUser, last_name, LAST_NAME)),
    is_active_column!(AdminUser).writable(&CellWriter {
        target: "is_active",
        field: BooleanField,
        save: AdminUser::save_active
    }),
    created_at_column!(AdminUser).read_only(),
    updated_at_column!(AdminUser).read_only(),
);

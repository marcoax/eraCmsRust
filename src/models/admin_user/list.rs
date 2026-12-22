use laravel::db::{self, Builder};
use laravel::model::update;
use serde::Serialize;
use serde_json::{Value, json};

use super::fields::{Email, FIRST_NAME, LAST_NAME};
use super::{AdminUser, reject_taken_email};
use crate::admin_fields::BooleanField;
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, CellSave, CellWriter, Column, ColumnKind, cell_writer, list_columns};
use crate::field_spec::FieldSpec;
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

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Self::find_or_fail(id).await
    }

    fn title(&self) -> &str {
        &self.email
    }

    async fn delete_record(self) -> laravel::Result<()> {
        db::transaction(async |_| {
            self.ensure_removable().await?;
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
            laravel::abort!(403);
        }
        Ok(())
    }

    /// The Profile, as eraCms PHP `AdminEditRole`.
    fn is_own_record(user: &AdminUser, id: u64) -> bool {
        user.id == id
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct AdminUserFilters {}

impl AdminList for AdminUser {
    type Filters = AdminUserFilters;
    type Page = ();

    fn list_query(user: &AdminUser) -> Builder<Self> {
        let query = Self::with_roles();
        if user.is_su() {
            query
        } else {
            query.doesnt_have_where(Self::roles, Role::name.eq(Role::SU))
        }
    }

    async fn list_page(_: &[Self]) -> laravel::Result<()> {
        Ok(())
    }

    fn filter(query: Builder<Self>, _: &str, _: &Self::Filters) -> Builder<Self> {
        query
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

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Self>> {
        Self::query().filter(Self::id.is_in(ids)).get().await
    }
}

impl AdminUser {
    pub(crate) fn save_active(mut self, active: bool, actor: AdminUser) -> CellSave {
        Box::pin(async move {
            db::transaction(async |_| {
                let su = actor.lock_su_while_logged_in().await?;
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
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|d| d.of(AdminUser::id))
        .read_only(),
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
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|d| d.of(AdminUser::is_active))
        .writable(&CellWriter {
            target: "is_active",
            field: BooleanField,
            save: AdminUser::save_active
        }),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|d| d.of(AdminUser::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|d| d.of(AdminUser::updated_at))
        .read_only(),
);

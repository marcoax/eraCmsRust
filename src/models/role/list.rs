use laravel::db::Builder;
use serde::Serialize;
use serde_json::{Value, json};

use super::{DISPLAY_NAME, LEVEL, NAME, Role, SuRoleProtected};
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, Column, ColumnKind, cell_writer, list_columns};
use crate::field_spec::FieldSpec;

impl AdminSection for Role {
    const SECTION: &'static str = "roles";
    const PAGE_TITLE: &'static str = "Role";

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Role::find_or_fail(id).await
    }

    fn title(&self) -> &str {
        &self.name
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }

    fn refused_deletion(error: &laravel::Error) -> Option<&'static str> {
        error.is::<SuRoleProtected>().then_some("list.roleProtected")
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct RoleFilters {}

impl AdminList for Role {
    type Filters = RoleFilters;

    type Page = ();

    fn list_query(_user: &crate::models::AdminUser) -> Builder<Role> {
        Role::query()
    }

    async fn list_page(_setting: &[Role]) -> laravel::Result<()> {
        Ok(())
    }

    fn filter(query: Builder<Role>, _key: &str, _filters: &RoleFilters) -> Builder<Role> {
        query
    }

    fn cell(&self, key: &str, _page: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "name" => json!(self.name),
            "display_name" => json!(self.display_name),
            "level" => json!(self.level),
            "description" => json!(self.description),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Role>> {
        Role::query().filter(Role::id.is_in(ids)).get().await
    }
}

list_columns!(
    Role,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Role::id))
        .read_only(),
    Column::new("name", "column.name", ColumnKind::Editable)
        .orderable(|direction| direction.of(Role::name))
        .writable(&cell_writer!(Role, name, NAME)),
    Column::new("display_name", "column.displayName", ColumnKind::Editable)
        .orderable(|direction| direction.of(Role::display_name))
        .writable(&cell_writer!(Role, display_name, DISPLAY_NAME)),
    Column::new("description", "column.description", ColumnKind::Text)
        .orderable(|direction| direction.of(Role::description))
        .read_only(),
    Column::new("level", "column.level", ColumnKind::Editable)
        .orderable(|direction| direction.of(Role::level))
        .writable(&cell_writer!(Role, level, LEVEL)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Role::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Role::updated_at))
        .read_only(),
);

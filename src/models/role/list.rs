use laravel::db::Builder;
use serde_json::{Value, json};

use super::{DISPLAY_NAME, LEVEL, NAME, Role, SuRoleProtected};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, NoFilters, cell_writer, created_at_column, id_column, list_columns,
    updated_at_column,
};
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

    fn title(&self) -> &str {
        &self.name
    }

    fn refused_deletion(error: &laravel::Error) -> Option<&'static str> {
        error.is::<SuRoleProtected>().then_some("list.roleProtected")
    }
}

impl AdminList for Role {
    type Filters = NoFilters;

    type Page = ();

    fn list_query(_user: &crate::models::AdminUser) -> Builder<Role> {
        Role::query()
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
}

list_columns!(
    Role,
    id_column!(Role).read_only(),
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
    created_at_column!(Role).read_only(),
    updated_at_column!(Role).read_only(),
);

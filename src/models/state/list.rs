use laravel::db::Builder;
use serde_json::{Value, json};

use super::{State, TITLE};
use crate::admin_fields::BooleanField;
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, NoFilters, cell_writer, created_at_column, id_column, is_active_column,
    list_columns, updated_at_column,
};
use crate::field_spec::FieldSpec;
use crate::models::AdminUser;

impl AdminSection for State {
    const SECTION: &'static str = "states";
    const PAGE_TITLE: &'static str = "State";

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }

    fn title(&self) -> &str {
        &self.title
    }
}

impl AdminList for State {
    type Filters = NoFilters;
    type Page = ();

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query().with(State::country)
    }

    fn cell(&self, key: &str, _: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "country" => json!(self.country.name),
            "title" => json!(self.title),
            "is_active" => json!(self.is_active),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }
}

list_columns!(
    State,
    id_column!(State).read_only(),
    Column::new("country", "column.country", ColumnKind::Relation).read_only(),
    Column::new("title", "column.title", ColumnKind::Editable)
        .orderable(|direction| direction.of(State::title))
        .writable(&cell_writer!(State, title, TITLE)),
    is_active_column!(State).writable(&cell_writer!(State, is_active, BooleanField)),
    created_at_column!(State).read_only(),
    updated_at_column!(State).read_only(),
);

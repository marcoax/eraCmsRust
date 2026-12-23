use serde_json::{Value, json};

use super::{Domain, DomainTranslation, VALUE};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, NoFilters, SORT, cell_writer, created_at_column, id_column, is_active_column,
    list_columns, updated_at_column,
};
use crate::field_spec::FieldSpec;
use crate::models::Translated;

impl AdminSection for Domain {
    const SECTION: &'static str = "domains";
    const PAGE_TITLE: &'static str = "Domain";
    const TRANSLATION: Option<Translated<Self>> = Some(Translated::RECORD);

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }
}

impl AdminList for Domain {
    type Filters = NoFilters;

    type Page = ();

    fn cell(&self, key: &str, _page: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "domain" => json!(self.domain),
            "title" => json!(self.translation.title),
            "value" => json!(self.value),
            "is_active" => json!(self.is_active),
            "sort" => json!(self.sort),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }
}

list_columns!(
    Domain,
    id_column!(Domain).read_only(),
    Column::new("domain", "column.domain", ColumnKind::Text)
        .orderable(|direction| direction.of(Domain::domain))
        .read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(DomainTranslation::title))
        .read_only(),
    Column::new("value", "column.value", ColumnKind::Editable).writable(&cell_writer!(Domain, value, VALUE)),
    is_active_column!(Domain).writable(&cell_writer!(Domain, is_active, BooleanField)),
    SORT.orderable(|direction| direction.of(Domain::sort))
        .writable(&cell_writer!(Domain, sort, SortField)),
    created_at_column!(Domain).read_only(),
    updated_at_column!(Domain).read_only(),
);

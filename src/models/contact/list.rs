use laravel::db::Builder;
use laravel::model::Relation;
use serde_json::{Value, json};

use super::Contact;
use crate::admin_fields::BooleanField;
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, NoFilters, cell_writer, created_at_column, id_column, list_columns,
    updated_at_column,
};
use crate::models::{AdminUser, HasTranslations, Product};

impl AdminSection for Contact {
    const SECTION: &'static str = "contacts";
    const PAGE_TITLE: &'static str = "Info Request";

    fn id(&self) -> u64 {
        self.id
    }

    fn title(&self) -> &str {
        self.name.as_deref().unwrap_or_default()
    }
}

impl AdminList for Contact {
    type Filters = NoFilters;
    type Page = ();

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query().with(Self::product.with(Product::translation))
    }

    fn cell(&self, key: &str, _: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "email" => json!(self.email),
            "name" => json!(self.name),
            "surname" => json!(self.surname),
            "company" => json!(self.company),
            "message" => json!(self.message),
            "product" => json!(self.product.as_ref().map(HasTranslations::primary_title)),
            "status" => json!(self.status),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }
}

list_columns!(
    Contact,
    id_column!(Contact).read_only(),
    Column::new("email", "column.email", ColumnKind::Text)
        .orderable(|direction| direction.nulls_lowest_text(Contact::email))
        .read_only(),
    Column::new("name", "column.name", ColumnKind::Text)
        .orderable(|direction| direction.nulls_lowest_text(Contact::name))
        .read_only(),
    Column::new("surname", "column.lastName", ColumnKind::Text)
        .orderable(|direction| direction.nulls_lowest_text(Contact::surname))
        .read_only(),
    Column::new("company", "column.company", ColumnKind::Text)
        .orderable(|direction| direction.nulls_lowest_text(Contact::company))
        .read_only(),
    Column::new("message", "column.message", ColumnKind::Text).read_only(),
    Column::new("product", "column.product", ColumnKind::Relation).read_only(),
    Column::new("status", "column.status", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Contact::status))
        .writable(&cell_writer!(Contact, status, BooleanField)),
    created_at_column!(Contact).read_only(),
    updated_at_column!(Contact).read_only(),
);

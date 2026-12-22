use laravel::db::Builder;
use serde_json::{Value, json};

use super::Contact;
use crate::admin_fields::BooleanField;
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, Column, ColumnKind, NoFilters, cell_writer, list_columns};
use crate::models::AdminUser;

impl AdminSection for Contact {
    const SECTION: &'static str = "contacts";
    const PAGE_TITLE: &'static str = "Info Request";

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Self::find_or_fail(id).await
    }

    fn title(&self) -> &str {
        self.name.as_deref().unwrap_or_default()
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }
}

impl AdminList for Contact {
    type Filters = NoFilters;
    type Page = ();

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query()
    }

    async fn list_page(_: &[Self]) -> laravel::Result<()> {
        Ok(())
    }

    fn cell(&self, key: &str, _: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "email" => json!(self.email),
            "name" => json!(self.name),
            "surname" => json!(self.surname),
            "company" => json!(self.company),
            "message" => json!(self.message),
            "status" => json!(self.status),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Self>> {
        Self::query().filter(Self::id.is_in(ids)).get().await
    }
}

list_columns!(
    Contact,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Contact::id))
        .read_only(),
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
    Column::new("status", "column.status", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Contact::status))
        .writable(&cell_writer!(Contact, status, BooleanField)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Contact::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Contact::updated_at))
        .read_only(),
);

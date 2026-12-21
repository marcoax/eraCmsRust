use laravel::db::Builder;
use serde::Serialize;
use serde_json::{Value, json};

use super::{Country, ISO_CODE, NAME, VAT};
use crate::admin_fields::BooleanField;
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, Column, ColumnKind, cell_writer, list_columns};
use crate::field_spec::FieldSpec;
use crate::models::AdminUser;

impl AdminSection for Country {
    const SECTION: &'static str = "countries";
    const PAGE_TITLE: &'static str = "Country";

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
        &self.name
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct CountryFilters {
    name: Option<String>,
    iso_code: Option<String>,
}

impl AdminList for Country {
    type Filters = CountryFilters;
    type Page = ();

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query()
    }

    async fn list_page(_: &[Self]) -> laravel::Result<()> {
        Ok(())
    }

    fn filter(query: Builder<Self>, key: &str, filters: &Self::Filters) -> Builder<Self> {
        match key {
            "name" => query.filter(filters.name.as_deref().map(|name| Self::name.contains(name))),
            "iso_code" => query.filter(filters.iso_code.as_deref().map(|code| Self::iso_code.contains(code))),
            _ => query,
        }
    }

    fn cell(&self, key: &str, _: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "name" => json!(self.name),
            "iso_code" => json!(self.iso_code),
            "vat" => json!(self.vat),
            "eu" => json!(self.eu),
            "is_active" => json!(self.is_active),
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Self>> {
        Self::query().filter(Self::id.is_in(ids)).get().await
    }
}

list_columns!(
    Country,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Country::id))
        .read_only(),
    Column::new("name", "column.name", ColumnKind::Editable)
        .orderable(|direction| direction.of(Country::name))
        .writable(&cell_writer!(Country, name, NAME)),
    Column::new("iso_code", "column.isoCode", ColumnKind::Editable)
        .orderable(|direction| direction.of(Country::iso_code))
        .writable(&cell_writer!(Country, iso_code, ISO_CODE)),
    Column::new("vat", "column.vat", ColumnKind::Editable)
        .orderable(|direction| direction.of(Country::vat))
        .writable(&cell_writer!(Country, vat, VAT)),
    Column::new("eu", "column.eu", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Country::eu))
        .writable(&cell_writer!(Country, eu, BooleanField)),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Country::is_active))
        .writable(&cell_writer!(Country, is_active, BooleanField)),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Country::updated_at))
        .read_only(),
);

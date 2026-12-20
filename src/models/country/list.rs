use laravel::db::Builder;
use serde::Serialize;
use serde_json::{Value, json};

use super::Country;
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList};
use crate::field_spec::FieldSpec;
use crate::models::AdminUser;

impl AdminSection for Country {
    const SECTION: &'static str = "countries";
    const PAGE_TITLE: &'static str = "Country";

    fn field_spec() -> FieldSpec {
        super::form::field_spec()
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

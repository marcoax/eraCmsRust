use laravel::db::Builder;
use serde::Serialize;
use serde_json::{Value, json};

use super::{DESCRIPTION, DOMAIN, Setting, VALUE};
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, Column, ColumnKind, FilterOption, MobileRole, cell_writer, list_columns};
use crate::field_spec::FieldSpec;

impl AdminSection for Setting {
    const SECTION: &'static str = "settings";
    const PAGE_TITLE: &'static str = "Setting";

    fn id(&self) -> u64 {
        self.id
    }

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Setting::find_or_fail(id).await
    }

    fn title(&self) -> &str {
        &self.key
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct SettingFilters {
    domain: Option<String>,
}

impl AdminList for Setting {
    type Filters = SettingFilters;

    type Page = ();

    fn list_query(_user: &crate::models::AdminUser) -> Builder<Setting> {
        Setting::query()
    }

    async fn list_page(_setting: &[Setting]) -> laravel::Result<()> {
        Ok(())
    }

    fn filter(query: Builder<Setting>, key: &str, filters: &SettingFilters) -> Builder<Setting> {
        match key {
            "domain" => query.filter(filters.domain.as_deref().map(|domain| Setting::domain.eq(domain))),
            _ => query,
        }
    }

    async fn filter_options(key: &str, _page: &(), _filters: &SettingFilters) -> laravel::Result<Vec<FilterOption>> {
        if key != "domain" {
            return Ok(Vec::new());
        }
        let domains: Vec<String> = Setting::query()
            .distinct()
            .order_by(Setting::domain.asc())
            .pluck(Setting::domain)
            .await?;

        Ok(domains
            .into_iter()
            .map(|domain| FilterOption {
                value: domain.clone(),
                label: domain,
            })
            .collect())
    }

    fn cell(&self, key: &str, _page: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "domain" => json!(self.domain),
            "key" => json!(self.key),
            "value" => json!(self.value),
            "description" => json!(self.description),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Setting>> {
        Setting::query().filter(Setting::id.is_in(ids)).get().await
    }
}

list_columns!(
    Setting,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Setting::id))
        .read_only(),
    Column::new("domain", "column.domain", ColumnKind::Editable)
        .orderable(|direction| direction.of(Setting::domain))
        .writable(&cell_writer!(Setting, domain, DOMAIN)),
    Column::new("key", "column.key", ColumnKind::Text)
        .mobile(MobileRole::Title)
        .orderable(|direction| direction.of(Setting::key))
        .read_only(),
    Column::new("value", "column.value", ColumnKind::Editable)
        .mobile(MobileRole::Control)
        .orderable(|direction| direction.of(Setting::value))
        .writable(&cell_writer!(Setting, value, VALUE)),
    Column::new("description", "column.description", ColumnKind::Editable)
        .orderable(|direction| direction.of(Setting::description))
        .writable(&cell_writer!(Setting, description, DESCRIPTION)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Setting::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Setting::updated_at))
        .read_only(),
);

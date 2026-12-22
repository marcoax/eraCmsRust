use laravel::db::Builder;
use serde_json::{Value, json};

use super::{DESCRIPTION, DOMAIN, Setting, VALUE};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, Filter, FilterOption, MobileRole, cell_writer, list_columns, list_filters,
};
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

list_filters!(
    #[laravel::query]
    Setting,
    SettingFilters,
    domain: String => Filter::distinct(
        "column.domain",
        |query, domain| query.filter(Setting::domain.eq(domain)),
        |_, _| Box::pin(domain_options()),
    ),
);

impl AdminList for Setting {
    type Filters = SettingFilters;

    type Page = ();

    fn list_query(_user: &crate::models::AdminUser) -> Builder<Setting> {
        Setting::query()
    }

    async fn list_page(_setting: &[Setting]) -> laravel::Result<()> {
        Ok(())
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

async fn domain_options() -> laravel::Result<Vec<FilterOption>> {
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

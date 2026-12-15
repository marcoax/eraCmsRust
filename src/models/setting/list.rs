use laravel::db::Builder;
use laravel::prelude::*;
use serde::Serialize;

use super::{DESCRIPTION, DOMAIN, Setting, VALUE};
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, FilterOption, ListChange, ListSection};

use crate::config::admin_list::SETTINGS;
use crate::http::handlers::admin::lists;
use laravel::model::update;
use serde_json::{Value, json};

impl AdminSection for Setting {
    const SECTION: &'static str = "settings";
    const PAGE_TITLE: &'static str = "Setting";

    fn id(&self) -> u64 {
        self.id
    }

    fn list_url() -> laravel::Result<String> {
        route!(lists::index::<Setting>)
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
    const LIST: &'static ListSection = &SETTINGS;

    type Filters = SettingFilters;

    type Page = ();

    fn list_query() -> Builder<Setting> {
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

    async fn change(mut self, change: ListChange) -> laravel::Result<()> {
        match change {
            ListChange::Domain(domain) => {
                let domain = DOMAIN
                    .validate_required("domain", domain, "list.domainRequired")
                    .await?;
                update!(self { domain: domain }).await?
            }
            ListChange::Value(value) => {
                VALUE.validate("value", value.as_deref()).await?;
                update!(self { value: value }).await?
            }
            ListChange::Description(description) => {
                DESCRIPTION.validate("description", description.as_deref()).await?;
                update!(self {
                    description: description
                })
                .await?
            }
            _ => laravel::abort!(403),
        };

        Ok(())
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Setting>> {
        Setting::query().filter(Setting::id.is_in(ids)).get().await
    }
}

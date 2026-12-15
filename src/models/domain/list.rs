use laravel::db::Builder;
use laravel::prelude::*;
use serde::Serialize;

use super::{Domain, DomainTranslation, VALUE};
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, ListChange, ListSection};

use crate::config::admin_list::DOMAINS;
use crate::config::website_locales::WebsiteLocales;
use crate::http::handlers::admin::lists;
use laravel::model::update;
use serde_json::{Value, json};

impl AdminSection for Domain {
    const SECTION: &'static str = "domains";
    const PAGE_TITLE: &'static str = "Domain";

    fn id(&self) -> u64 {
        self.id
    }

    fn list_url() -> laravel::Result<String> {
        route!(lists::index::<Domain>)
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Domain::query().with(Domain::translation).find_or_fail(id).await
    }

    fn title(&self) -> &str {
        &self.translation.title
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }
}

/// The Domain list has no filters.
#[laravel::query]
#[derive(Serialize)]
pub struct DomainFilters {}

impl AdminList for Domain {
    const LIST: &'static ListSection = &DOMAINS;

    type Filters = DomainFilters;

    type Page = ();

    fn list_query() -> Builder<Domain> {
        let config = laravel::config();
        let primary = config.section::<WebsiteLocales>().primary.clone();

        Domain::query()
            .join(
                "domain_translations",
                DomainTranslation::domain_id.eq(Domain::id) & DomainTranslation::locale.eq(primary),
            )
            .with(Domain::translation)
    }

    async fn list_page(_domains: &[Domain]) -> laravel::Result<()> {
        Ok(())
    }

    fn filter(query: Builder<Domain>, _key: &str, _filters: &DomainFilters) -> Builder<Domain> {
        query
    }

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

    async fn change(mut self, change: ListChange) -> laravel::Result<()> {
        match change {
            ListChange::IsActive(is_active) => update!(self { is_active: is_active }).await?,
            ListChange::TopMenu(_) => laravel::abort!(403),
            ListChange::Sort(sort) => update!(self { sort: sort }).await?,
            ListChange::Value(value) => {
                let value = VALUE.validate_required("value", value, "list.valueRequired").await?;
                update!(self { value: value }).await?
            }
            ListChange::Domain(_) => laravel::abort!(403),
            ListChange::Description(_) => laravel::abort!(403),
            ListChange::Name(_) => laravel::abort!(403),
            ListChange::DisplayName(_) => laravel::abort!(403),
            ListChange::Level(_) => laravel::abort!(403),
        };

        Ok(())
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Domain>> {
        Domain::query().filter(Domain::id.is_in(ids)).get().await
    }
}

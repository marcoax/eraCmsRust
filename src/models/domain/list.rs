use crate::admin_fields::TextField;
use crate::field_spec::{Field, FieldSpec};
use laravel::db::Builder;
use serde::Serialize;

use super::{Domain, DomainTranslation};
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList};

use crate::config::website_locales::WebsiteLocales;
use serde_json::{Value, json};

impl AdminSection for Domain {
    const SECTION: &'static str = "domains";
    const PAGE_TITLE: &'static str = "Domain";

    fn field_spec() -> FieldSpec {
        FieldSpec::translated(Self::SECTION, Self::TRANSLATED_ATTRIBUTES)
            .add(Field::text("title", TextField { max_length: Some(255) }).required())
    }

    fn id(&self) -> u64 {
        self.id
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
    type Filters = DomainFilters;

    type Page = ();

    fn list_query(_user: &crate::models::AdminUser) -> Builder<Domain> {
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

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Domain>> {
        Domain::query().filter(Domain::id.is_in(ids)).get().await
    }
}

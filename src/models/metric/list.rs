use crate::field_spec::{Field, FieldSpec};
use laravel::db::Builder;
use laravel::validation::Sometimes::Present;
use serde::Serialize;
use serde_json::{Value, json};

use super::{Metric, MetricTranslation};
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, CellSave};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;

impl AdminSection for Metric {
    const SECTION: &'static str = "metrics";
    const PAGE_TITLE: &'static str = "Metrics";

    fn field_spec() -> FieldSpec {
        FieldSpec::translated(Self::SECTION, Self::TRANSLATED_ATTRIBUTES)
            .add(Field::required_text("title", super::TITLE))
    }

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Self::query().with(Self::translation).find_or_fail(id).await
    }

    fn title(&self) -> &str {
        &self.translation.title
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct MetricFilters {}

impl AdminList for Metric {
    type Filters = MetricFilters;
    type Page = ();

    fn list_query(_: &AdminUser) -> Builder<Self> {
        let primary = laravel::config().section::<WebsiteLocales>().primary.clone();

        Self::query()
            .join(
                "metric_translations",
                MetricTranslation::metric_id.eq(Self::id) & MetricTranslation::locale.eq(primary),
            )
            .with(Self::translation)
    }

    async fn list_page(_: &[Self]) -> laravel::Result<()> {
        Ok(())
    }

    fn filter(query: Builder<Self>, _: &str, _: &Self::Filters) -> Builder<Self> {
        query
    }

    fn cell(&self, key: &str, _: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "title" => json!(self.translation.title),
            "value" => json!(self.value),
            "unit" => json!(self.unit),
            "is_active" => json!(self.is_active),
            "sort" => json!(self.sort),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Self>> {
        Self::query().filter(Self::id.is_in(ids)).get().await
    }
}

impl Metric {
    /// The list edits the Primary Locale title, where eraCms PHP edits the admin's own language: the admin keeps
    /// content in the Primary Locale (#171). The other translations stay as they are.
    pub fn save_primary_title(self, title: String, _: AdminUser) -> CellSave {
        Box::pin(async move {
            let primary = laravel::config().section::<WebsiteLocales>().primary.clone();
            let stored = self.translation_in(&primary).await?;
            MetricTranslation::save(
                &self,
                &primary,
                super::MetricTextInput {
                    title: Present(Some(title)),
                },
                stored,
            )
            .await
        })
    }
}

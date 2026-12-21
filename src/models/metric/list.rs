use laravel::db::Builder;
use laravel::validation::Sometimes::Present;
use serde::Serialize;
use serde_json::{Value, json};

use super::{Metric, MetricTranslation, UNIT, ValueField};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, CellSave, CellWriter, Column, ColumnKind, SORT, cell_writer, list_columns};
use crate::config::website_locales::WebsiteLocales;
use crate::field_spec::FieldSpec;
use crate::models::AdminUser;
use crate::models::translated_text::TITLE;

impl AdminSection for Metric {
    const SECTION: &'static str = "metrics";
    const PAGE_TITLE: &'static str = "Metrics";

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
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

list_columns!(
    Metric,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Metric::id))
        .read_only(),
    Column::new("title", "column.title", ColumnKind::Editable)
        .class("w-2/12")
        .orderable(|direction| direction.of(MetricTranslation::title))
        .writable(&CellWriter {
            target: "title",
            field: TITLE,
            save: Metric::save_primary_title
        }),
    Column::new("value", "column.value", ColumnKind::Editable)
        .class("w-1/12")
        .orderable(|direction| direction.of(Metric::value))
        .writable(&cell_writer!(Metric, value, ValueField)),
    Column::new("unit", "column.unit", ColumnKind::Editable)
        .class("w-1/12")
        .orderable(|direction| direction.of(Metric::unit))
        .writable(&cell_writer!(Metric, unit, UNIT)),
    SORT.orderable(|direction| direction.nulls_lowest_int(Metric::sort))
        .writable(&cell_writer!(Metric, sort, SortField)),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Metric::is_active))
        .writable(&cell_writer!(Metric, is_active, BooleanField)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Metric::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Metric::updated_at))
        .read_only(),
);

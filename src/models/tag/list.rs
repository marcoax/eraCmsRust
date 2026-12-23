use laravel::db::Builder;
use serde_json::{Value, json};

use super::{Tag, TagTranslation};
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, Column, ColumnKind, NoFilters, list_columns};
use crate::field_spec::FieldSpec;
use crate::models::{AdminUser, TranslationBuilder};

impl AdminSection for Tag {
    const SECTION: &'static str = "tags";
    const PAGE_TITLE: &'static str = "Tags";

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Self::query().with_translation().find_or_fail(id).await
    }

    fn title(&self) -> &str {
        self.translation.as_ref().map_or("", |text| &text.title)
    }
}

impl AdminList for Tag {
    type Filters = NoFilters;
    type Page = ();

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query().left_join_translation()
    }

    fn cell(&self, key: &str, _: &()) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "title" => json!(self.title()),
            "slug" => json!(self.slug),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }
}

list_columns!(
    Tag,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Tag::id))
        .read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(TagTranslation::title))
        .read_only(),
    Column::new("slug", "column.slug", ColumnKind::Text)
        .orderable(|direction| direction.of(Tag::slug))
        .read_only(),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Tag::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Tag::updated_at))
        .read_only(),
);

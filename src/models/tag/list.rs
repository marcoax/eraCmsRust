use laravel::db::Builder;
use serde_json::{Value, json};

use super::{Tag, TagTranslation};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, NoFilters, created_at_column, id_column, list_columns, updated_at_column,
};
use crate::field_spec::FieldSpec;
use crate::models::{AdminUser, Translated, TranslationBuilder};

impl AdminSection for Tag {
    const SECTION: &'static str = "tags";
    const PAGE_TITLE: &'static str = "Tags";
    const TRANSLATION: Option<Translated<Self>> = Some(Translated::RECORD);

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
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
    id_column!(Tag).read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(TagTranslation::title))
        .read_only(),
    Column::new("slug", "column.slug", ColumnKind::Text)
        .orderable(|direction| direction.of(Tag::slug))
        .read_only(),
    created_at_column!(Tag).read_only(),
    updated_at_column!(Tag).read_only(),
);

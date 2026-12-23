use laravel::db::Builder;
use laravel::model::{Column as ModelColumn, Relation};
use serde_json::{Value, json};

use super::{Category, CategoryTranslation};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, Direction, NoFilters, SORT, Thumbnails, cell_writer, created_at_column,
    id_column, is_active_column, list_columns, updated_at_column,
};
use crate::field_spec::FieldSpec;
use crate::models::{AdminUser, Translated, TranslationBuilder};

impl AdminSection for Category {
    const SECTION: &'static str = "categories";
    const PAGE_TITLE: &'static str = "Product Categories";
    const ATTACHED_MEDIA: &'static [ModelColumn<Self, Option<u64>>] = &[Category::image_media_id];
    const TRANSLATION: Option<Translated<Self>> = Some(Translated::RECORD);

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }
}

impl AdminList for Category {
    type Filters = NoFilters;
    type Page = Thumbnails;

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query().left_join_translation().with_count(Self::products)
    }

    fn cell(&self, key: &str, thumbnails: &Thumbnails) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "image" => thumbnails.cell(self),
            "title" => json!(self.title()),
            "slug" => json!(self.translation.as_ref().and_then(|text| text.slug.as_deref())),
            "products_count" => json!(self.products.count()),
            "is_active" => json!(self.is_active),
            "sort" => json!(self.sort),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }
}

list_columns!(
    Category,
    id_column!(Category).read_only(),
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(CategoryTranslation::title))
        .read_only(),
    Column::new("slug", "column.slug", ColumnKind::Text)
        .orderable(|direction| direction.nulls_lowest_text(CategoryTranslation::slug))
        .read_only(),
    Column::new("products_count", "column.products", ColumnKind::Text)
        .orderable(|direction| match direction {
            Direction::Asc => Category::products.count().asc(),
            Direction::Desc => Category::products.count().desc(),
        })
        .read_only(),
    is_active_column!(Category).writable(&cell_writer!(Category, is_active, BooleanField)),
    SORT.orderable(|direction| direction.nulls_lowest_int(Category::sort))
        .writable(&cell_writer!(Category, sort, SortField)),
    created_at_column!(Category).read_only(),
    updated_at_column!(Category).read_only(),
);

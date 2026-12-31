use laravel::db::Builder;
use laravel::model::{Column as ModelColumn, Relation};
use serde_json::{Value, json};

use super::fields::CODE;
use super::{Category, Product, ProductTranslation};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, ExportColumn, MobileRole, NoFilters, SORT, Thumbnails, cell_writer,
    created_at_column, id_column, is_active_column, list_columns, updated_at_column,
};
use crate::field_spec::FieldSpec;
use crate::models::{AdminUser, HasTranslations, Translated, TranslationBuilder};

impl AdminSection for Product {
    const SECTION: &'static str = "products";
    const PAGE_TITLE: &'static str = "Product";
    const ATTACHED_MEDIA: &'static [ModelColumn<Self, Option<u64>>] = &[Product::image_media_id, Product::doc_media_id];
    const TRANSLATION: Option<Translated<Self>> = Some(Translated::RECORD);

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }
}

impl AdminList for Product {
    type Filters = NoFilters;
    type Page = Thumbnails;
    const THUMBNAIL: ModelColumn<Self, Option<u64>> = Self::image_media_id;
    const EXPORT_COLUMNS: &'static [ExportColumn<Self>] = &[
        ExportColumn::text("Code", |product| product.code.clone()),
        ExportColumn::integer("id", |product| product.id),
        ExportColumn::text("Title", |product| Some(product.translation.title.clone())),
    ];

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query()
            .join_translation()
            .with(Self::category.with(Category::translation))
    }

    fn cell(&self, key: &str, thumbnails: &Thumbnails) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "category" => json!(self.category.as_ref().map(HasTranslations::primary_title)),
            "image" => thumbnails.cell(self),
            "code" => json!(self.code),
            "title" => json!(self.translation.title),
            "price" => json!(self.price),
            "full_price" => json!(self.full_price),
            "is_active" => json!(self.is_active),
            "on_sale" => json!(self.on_sale),
            "sort" => json!(self.sort),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }
}

list_columns!(
    Product,
    id_column!(Product).read_only(),
    Column::new("category", "column.category", ColumnKind::Relation).read_only(),
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("code", "column.code", ColumnKind::Editable)
        .orderable(|direction| direction.nulls_lowest_text(Product::code))
        .writable(&cell_writer!(Product, code, CODE)),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(ProductTranslation::title))
        .read_only(),
    Column::new("price", "column.price", ColumnKind::Text)
        .orderable(|direction| direction.nulls_lowest_decimal(Product::price))
        .class("font-mono")
        .mobile(MobileRole::Meta)
        .read_only(),
    Column::new("full_price", "column.fullPrice", ColumnKind::Text)
        .orderable(|direction| direction.nulls_lowest_decimal(Product::full_price))
        .class("font-mono")
        .read_only(),
    is_active_column!(Product).writable(&cell_writer!(Product, is_active, BooleanField)),
    Column::new("on_sale", "column.onSale", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Product::on_sale))
        .writable(&cell_writer!(Product, on_sale, BooleanField)),
    SORT.orderable(|direction| direction.nulls_lowest_int(Product::sort))
        .writable(&cell_writer!(Product, sort, SortField)),
    created_at_column!(Product).read_only(),
    updated_at_column!(Product).read_only(),
);

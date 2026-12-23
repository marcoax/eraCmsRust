use laravel::model::Column as ModelColumn;
use serde_json::{Value, json};

use super::{HpSlider, HpSliderTranslation};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, Filter, SORT, Thumbnails, cell_writer, created_at_column, id_column,
    is_active_column, list_columns, list_filters, updated_at_column,
};
use crate::field_spec::FieldSpec;
use crate::models::Translated;

impl AdminSection for HpSlider {
    const SECTION: &'static str = "hpsliders";
    const PAGE_TITLE: &'static str = "Home Sliders";
    const ATTACHED_MEDIA: &'static [ModelColumn<Self, Option<u64>>] = &[HpSlider::image_media_id];
    const TRANSLATION: Option<Translated<Self>> = Some(Translated::RECORD);

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }
}

list_filters!(
    #[laravel::query]
    HpSlider,
    HpSliderFilters,
    #[validate(max_value(1))]
    is_active: u8 => Filter::active_status("column.isActive"),
);

impl AdminList for HpSlider {
    type Filters = HpSliderFilters;
    type Page = Thumbnails;

    fn cell(&self, key: &str, thumbnails: &Thumbnails) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "image" => thumbnails.cell(self),
            "title" => json!(self.translation.title),
            "is_active" => json!(self.is_active),
            "sort" => json!(self.sort),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }
}

list_columns!(
    HpSlider,
    id_column!(HpSlider).read_only(),
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(HpSliderTranslation::title))
        .read_only(),
    is_active_column!(HpSlider).writable(&cell_writer!(HpSlider, is_active, BooleanField)),
    SORT.orderable(|direction| direction.nulls_lowest_int(HpSlider::sort))
        .writable(&cell_writer!(HpSlider, sort, SortField)),
    created_at_column!(HpSlider).read_only(),
    updated_at_column!(HpSlider).read_only(),
);

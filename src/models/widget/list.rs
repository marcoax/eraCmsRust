use laravel::model::Column as ModelColumn;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use super::{Widget, WidgetTranslation};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, DateFilter, DateMode, Filter, SORT, Thumbnails, cell_writer, list_columns,
    list_filters,
};
use crate::field_spec::FieldSpec;
use crate::models::Translated;

impl AdminSection for Widget {
    const SECTION: &'static str = "widgets";
    const PAGE_TITLE: &'static str = "Widgets";
    const ATTACHED_MEDIA: &'static [ModelColumn<Self, Option<u64>>] = &[Widget::image_media_id];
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
    Widget,
    WidgetFilters,
    #[validate(max_length(255))]
    code: String => Filter::text("column.code", |query, code| query.filter(Widget::code.contains(code))),
    #[validate(max_length(255))]
    title: String => Filter::text("column.title", |query, title| {
        query.filter(WidgetTranslation::title.contains(title))
    }),
    dates(from_date, to_date): Date => DateFilter::new(Widget::date_start, DateMode::SingleDay),
    #[validate(max_value(1))]
    is_active: u8 => Filter::active_status("column.isActive"),
);

impl AdminList for Widget {
    type Filters = WidgetFilters;
    type Page = Thumbnails;

    fn cell(&self, key: &str, thumbnails: &Thumbnails) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "image" => thumbnails.cell(self),
            "code" => json!(self.code),
            "title" => json!(self.translation.title),
            "date_start" => admin_list::calendar_date(self.date_start),
            "date_end" => admin_list::calendar_date(self.date_end),
            "is_active" => json!(self.is_active),
            "sort" => json!(self.sort),
            _ => Value::Null,
        })
    }
}

list_columns!(
    Widget,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Widget::id))
        .read_only(),
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("code", "column.code", ColumnKind::Text)
        .orderable(|direction| direction.nulls_lowest_text(Widget::code))
        .read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(WidgetTranslation::title))
        .read_only(),
    Column::new("date_start", "column.dateStart", ColumnKind::Date)
        .orderable(|direction| direction.nulls_lowest_date(Widget::date_start))
        .read_only(),
    Column::new("date_end", "column.dateEnd", ColumnKind::Date)
        .orderable(|direction| direction.nulls_lowest_date(Widget::date_end))
        .read_only(),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Widget::is_active))
        .writable(&cell_writer!(Widget, is_active, BooleanField)),
    SORT.orderable(|direction| direction.nulls_lowest_int(Widget::sort))
        .writable(&cell_writer!(Widget, sort, SortField)),
);

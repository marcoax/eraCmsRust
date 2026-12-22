use laravel::db::Builder;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use super::{Widget, WidgetTranslation};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, DateFilter, DateMode, Filter, SORT, Thumbnails, cell_writer, list_columns,
    list_filters,
};
use crate::config::website_locales::WebsiteLocales;
use crate::field_spec::FieldSpec;
use crate::models::AdminUser;

impl AdminSection for Widget {
    const SECTION: &'static str = "widgets";
    const PAGE_TITLE: &'static str = "Widgets";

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

    fn list_query(_: &AdminUser) -> Builder<Self> {
        let primary = laravel::config().section::<WebsiteLocales>().primary.clone();

        Self::query()
            .join(
                "widget_translations",
                WidgetTranslation::widget_id.eq(Self::id) & WidgetTranslation::locale.eq(primary),
            )
            .with(Self::translation)
    }

    async fn list_page(widgets: &[Self]) -> laravel::Result<Thumbnails> {
        Thumbnails::of(widgets.iter().map(|widget| widget.image_media_id)).await
    }

    fn cell(&self, key: &str, thumbnails: &Thumbnails) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "image" => thumbnails.cell(self.image_media_id),
            "code" => json!(self.code),
            "title" => json!(self.translation.title),
            "date_start" => admin_list::calendar_date(self.date_start),
            "date_end" => admin_list::calendar_date(self.date_end),
            "is_active" => json!(self.is_active),
            "sort" => json!(self.sort),
            _ => Value::Null,
        })
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Self>> {
        Self::query().filter(Self::id.is_in(ids)).get().await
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

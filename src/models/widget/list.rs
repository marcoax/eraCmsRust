use crate::field_spec::{Field, FieldSpec};
use laravel::db::Builder;
use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::{Value, json};

use super::{Widget, WidgetTranslation};
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, Thumbnails};
use crate::config::website_locales::WebsiteLocales;
use crate::models::AdminUser;

impl AdminSection for Widget {
    const SECTION: &'static str = "widgets";
    const PAGE_TITLE: &'static str = "Widgets";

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
pub struct WidgetFilters {
    #[validate(max_length(255))]
    code: Option<String>,
    #[validate(max_length(255))]
    title: Option<String>,
    from_date: Option<Date>,
    to_date: Option<Date>,
    #[validate(max_value(1))]
    is_active: Option<u8>,
}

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

    fn filter(query: Builder<Self>, key: &str, filters: &Self::Filters) -> Builder<Self> {
        match key {
            "code" => query.filter(filters.code.as_deref().map(|code| Widget::code.contains(code))),
            "title" => query.filter(
                filters
                    .title
                    .as_deref()
                    .map(|title| WidgetTranslation::title.contains(title)),
            ),
            "from_date" => match (filters.from_date, filters.to_date) {
                (Some(from), Some(_)) => query.filter(Widget::date_start.ge(from)),
                (Some(day), None) => query.filter(Widget::date_start.eq(day)),
                _ => query,
            },
            "to_date" => match (filters.from_date, filters.to_date) {
                (Some(_), Some(to)) => query.filter(Widget::date_start.le(to)),
                (None, Some(day)) => query.filter(Widget::date_start.eq(day)),
                _ => query,
            },
            "is_active" => query.filter(filters.is_active.map(|active| Widget::is_active.eq(active == 1))),
            _ => query,
        }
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

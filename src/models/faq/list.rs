use laravel::db::Builder;
use laravel::model::Column as ModelColumn;
use serde_json::{Value, json};

use super::{Faq, FaqTranslation};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{self, AdminList, Column, ColumnKind, NoFilters, SORT, Thumbnails, cell_writer, list_columns};
use crate::config::website_locales::WebsiteLocales;
use crate::field_spec::FieldSpec;
use crate::models::AdminUser;

impl AdminSection for Faq {
    const SECTION: &'static str = "faqs";
    const PAGE_TITLE: &'static str = "FAQ";
    const ATTACHED_MEDIA: &'static [ModelColumn<Self, Option<u64>>] = &[Faq::image_media_id];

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
}

impl AdminList for Faq {
    type Filters = NoFilters;
    type Page = Thumbnails;

    fn list_query(_: &AdminUser) -> Builder<Self> {
        let primary = laravel::config().section::<WebsiteLocales>().primary.clone();

        Self::query()
            .join(
                "faq_translations",
                FaqTranslation::faq_id.eq(Self::id) & FaqTranslation::locale.eq(primary),
            )
            .with(Self::translation)
    }

    async fn list_page(faqs: &[Self]) -> laravel::Result<Thumbnails> {
        Thumbnails::of(faqs.iter().map(|faq| faq.image_media_id)).await
    }

    fn cell(&self, key: &str, thumbnails: &Thumbnails) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "image" => thumbnails.cell(self.image_media_id),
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
    Faq,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Faq::id))
        .read_only(),
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(FaqTranslation::title))
        .read_only(),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Faq::is_active))
        .writable(&cell_writer!(Faq, is_active, BooleanField)),
    SORT.orderable(|direction| direction.nulls_lowest_int(Faq::sort))
        .writable(&cell_writer!(Faq, sort, SortField)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Faq::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Faq::updated_at))
        .read_only(),
);

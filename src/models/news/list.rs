use laravel::db::Builder;
use laravel::model::{Column as ModelColumn, Relation};
use laravel::time::civil::Date;
use serde_json::{Value, json};

use super::{News, NewsTranslation, Tag};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, DateFilter, DateMode, ExportColumn, Filter, SORT, Thumbnails, cell_writer,
    created_at_column, is_active_column, list_columns, list_filters, updated_at_column,
};
use crate::field_spec::FieldSpec;
use crate::models::{AdminUser, Translated, TranslationBuilder};

impl AdminSection for News {
    const SECTION: &'static str = "news";
    const PAGE_TITLE: &'static str = "News";
    const ATTACHED_MEDIA: &'static [ModelColumn<Self, Option<u64>>] = &[News::image_media_id, News::doc_media_id];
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
    News,
    NewsFilters,
    dates(from_date, to_date): Date => DateFilter::new(News::published_at, DateMode::SingleDay),
    #[validate(max_length(255))]
    title: String => Filter::text("column.title", |query, title| {
        query.filter(NewsTranslation::title.contains(title))
    }),
    tags: u64 => Filter::relation(
        "list.searchByTags",
        |query, tag_id| query.has_where(News::tags, Tag::id.eq(tag_id)),
        |_, _| Box::pin(Tag::filter_options()),
    ),
);

impl AdminList for News {
    type Filters = NewsFilters;
    type Page = Thumbnails;
    const THUMBNAIL: ModelColumn<Self, Option<u64>> = Self::image_media_id;
    const EXPORT_COLUMNS: &'static [ExportColumn<Self>] = &[
        ExportColumn::integer("id", |news| news.id),
        ExportColumn::date("published_at", "%Y-%m-%d 00:00:00", |news| news.published_at),
        ExportColumn::text("Title", |news| Some(news.translation.title.clone())),
        ExportColumn::text("Description", |news| news.translation.description.clone()),
        ExportColumn::text("Slug", |news| news.translation.slug.clone()),
        ExportColumn::text("Sort", |news| news.sort.map(|sort| sort.to_string())),
        ExportColumn::timestamp("created_at", "%Y-%m-%d %H:%M:%S", |news| news.created_at),
    ];

    fn list_query(_: &AdminUser) -> Builder<Self> {
        Self::query().join_translation().with(Self::tags.with(Tag::translation))
    }

    fn cell(&self, key: &str, thumbnails: &Thumbnails) -> laravel::Result<Value> {
        Ok(match key {
            "image" => thumbnails.cell(self),
            "published_at" => admin_list::calendar_date(self.published_at),
            "title" => json!(self.translation.title),
            "slug" => json!(self.translation.slug),
            "tags" => json!(self.tag_titles()),
            "is_active" => json!(self.is_active),
            "sort" => json!(self.sort),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }
}

list_columns!(
    News,
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("published_at", "column.publishedAt", ColumnKind::Date)
        .orderable(|direction| direction.nulls_lowest_date(News::published_at))
        .read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(NewsTranslation::title))
        .read_only(),
    Column::new("slug", "column.slug", ColumnKind::Text)
        .orderable(|direction| direction.nulls_lowest_text(NewsTranslation::slug))
        .read_only(),
    Column::new("tags", "column.tags", ColumnKind::Relation).read_only(),
    is_active_column!(News).writable(&cell_writer!(News, is_active, BooleanField)),
    SORT.orderable(|direction| direction.nulls_lowest_int(News::sort))
        .writable(&cell_writer!(News, sort, SortField)),
    created_at_column!(News).read_only(),
    updated_at_column!(News).read_only(),
);

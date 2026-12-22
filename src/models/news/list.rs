use laravel::db::Builder;
use laravel::model::{Column as ModelColumn, Relation};
use laravel::time::civil::Date;
use serde_json::{Value, json};

use super::{News, NewsTranslation, Tag};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, DateFilter, DateMode, Filter, FilterOption, SORT, Thumbnails, cell_writer,
    list_columns, list_filters,
};
use crate::config::website_locales::WebsiteLocales;
use crate::field_spec::FieldSpec;
use crate::models::AdminUser;

impl AdminSection for News {
    const SECTION: &'static str = "news";
    const PAGE_TITLE: &'static str = "News";
    const ATTACHED_MEDIA: &'static [ModelColumn<Self, Option<u64>>] = &[News::image_media_id, News::doc_media_id];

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
        |_, _| Box::pin(tag_options(|id, label| FilterOption { value: id.to_string(), label })),
    ),
);

impl AdminList for News {
    type Filters = NewsFilters;
    type Page = Thumbnails;

    fn list_query(_: &AdminUser) -> Builder<Self> {
        let primary = laravel::config().section::<WebsiteLocales>().primary.clone();

        Self::query()
            .join(
                "news_translations",
                NewsTranslation::news_id.eq(Self::id) & NewsTranslation::locale.eq(primary),
            )
            .with((Self::translation, Self::tags.with(Tag::translation)))
    }

    async fn list_page(records: &[Self]) -> laravel::Result<Thumbnails> {
        Thumbnails::of(records.iter().map(|news| news.image_media_id)).await
    }

    fn cell(&self, key: &str, thumbnails: &Thumbnails) -> laravel::Result<Value> {
        Ok(match key {
            "image" => thumbnails.cell(self.image_media_id),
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

impl News {
    fn tag_titles(&self) -> String {
        let mut tags: Vec<_> = self.tags.iter().collect();
        tags.sort_by_key(|tag| tag.id);
        let titles: Vec<_> = tags.iter().map(|tag| tag.translation.title.as_str()).collect();

        titles.join(" ")
    }
}

/// Every Tag with its title in the Primary Locale, for the form and the filter.
pub(super) async fn tag_options<T>(option: impl Fn(u64, String) -> T) -> laravel::Result<Vec<T>> {
    let tags = Tag::query().with(Tag::translation).order_by(Tag::id).get().await?;

    Ok(tags
        .iter()
        .map(|tag| option(tag.id, tag.translation.title.clone()))
        .collect())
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
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(News::is_active))
        .writable(&cell_writer!(News, is_active, BooleanField)),
    SORT.orderable(|direction| direction.nulls_lowest_int(News::sort))
        .writable(&cell_writer!(News, sort, SortField)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(News::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(News::updated_at))
        .read_only(),
);

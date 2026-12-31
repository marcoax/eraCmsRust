use laravel::model::Column as ModelColumn;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use super::{Example, ExampleTranslation};
use crate::admin_fields::SortField;
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, DateFilter, DateMode, ExportColumn, Filter, FilterOption, FilterOptions,
    ListPage, SORT, Suggestion, Thumbnails, cell_writer, created_at_column, id_column, is_active_column, list_columns,
    list_filters, updated_at_column,
};
use crate::config::website_locales::WebsiteLocales;
use crate::field_spec::FieldSpec;
use crate::models::{Article, ArticleTranslation, Translated, TranslationBuilder};

impl AdminSection for Example {
    const SECTION: &'static str = "examples";
    const PAGE_TITLE: &'static str = "Examples";
    const ATTACHED_MEDIA: &'static [ModelColumn<Self, Option<u64>>] = &[
        Example::image_media_id,
        Example::doc_media_id,
        Example::image_crop_media_id,
    ];
    const TRANSLATION: Option<Translated<Self>> = Some(Translated::RECORD);

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }
}

#[derive(Default)]
pub struct ExamplesPage {
    thumbnails: Thumbnails,
    article_titles: Vec<(u64, String)>,
    custom_titles: Vec<String>,
}

list_filters!(
    #[laravel::query]
    Example,
    ExampleFilters,
    #[validate(min_value(1), max_value(9223372036854775807))]
    article_id: u64 => Filter::relation(
        "column.article",
        |query, id| query.filter(Example::article_id.eq(id)),
        |page, _| article_options(page),
    ),
    #[validate(min_value(1), max_value(9223372036854775807))]
    article_2_id: u64 => Filter::suggest(
        "column.article2",
        |query, id| query.filter(Example::article_2_id.eq(id)),
        |term| Box::pin(Example::article_suggestions(term)),
        selected_article,
    )
    .roles(&["su", "admin"]),
    dates(from_date, to_date): Date => DateFilter::new(Example::date, DateMode::OpenEnded),
    #[validate(max_length(255))]
    title: String => Filter::text("column.title", |query, title| {
        query.filter(ExampleTranslation::title.contains(title))
    }),
    #[validate(max_length(255))]
    slug: String => Filter::text("column.slug", |query, slug| {
        query.filter(ExampleTranslation::slug.contains(slug))
    }),
    sort: i32 => Filter::number("column.sort", |query, sort| query.filter(Example::sort.eq(sort))),
);

impl ExamplesPage {
    fn article_title(&self, id: u64) -> Option<&String> {
        self.article_titles
            .iter()
            .find(|(article_id, _)| *article_id == id)
            .map(|(_, title)| title)
    }
}

impl ListPage<Example> for ExamplesPage {
    async fn load(examples: &[Example]) -> laravel::Result<Self> {
        let article_titles = Article::query().titles().await?;
        if examples.is_empty() {
            return Ok(ExamplesPage {
                article_titles,
                ..Default::default()
            });
        }

        let custom_titles = ExampleTranslation::query()
            .filter(ExampleTranslation::locale.eq(&laravel::config().section::<WebsiteLocales>().primary))
            .order_by(ExampleTranslation::example_id)
            .pluck(ExampleTranslation::title)
            .await?;

        Ok(ExamplesPage {
            thumbnails: Thumbnails::load(examples).await?,
            article_titles,
            custom_titles,
        })
    }
}

impl AdminList for Example {
    type Filters = ExampleFilters;

    type Page = ExamplesPage;
    const THUMBNAIL: ModelColumn<Self, Option<u64>> = Example::image_media_id;
    const EXPORT_COLUMNS: &'static [ExportColumn<Self>] = &[
        ExportColumn::integer("id", |example| example.id),
        ExportColumn::text("Title", |example| Some(example.translation.title.clone())),
        ExportColumn::text("Slug", |example| example.translation.slug.clone()),
        ExportColumn::text("Sort", |example| Some(example.sort.to_string())),
    ];

    fn custom_titles(page: &ExamplesPage) -> &[String] {
        &page.custom_titles
    }

    fn cell(&self, key: &str, page: &ExamplesPage) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "date" => admin_list::calendar_date(self.date),
            "article" => json!(self.article_id.and_then(|id| page.article_title(id))),
            "article_2" => json!(self.article_2_id.and_then(|id| page.article_title(id))),
            "image" => page.thumbnails.cell(self),
            "title" | "readonly" | "custom" => json!(self.translation.title),
            "slug" => json!(self.translation.slug),
            "is_active" => json!(self.is_active),
            "sort" => json!(self.sort),
            "color" => json!(self.color),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }
}

fn article_options(page: &ExamplesPage) -> FilterOptions {
    let options: Vec<FilterOption> = page
        .article_titles
        .iter()
        .map(|(id, label)| FilterOption {
            value: id.to_string(),
            label: label.clone(),
        })
        .collect();

    Box::pin(async move { Ok(options) })
}

fn selected_article(page: &ExamplesPage, id: Option<u64>) -> FilterOptions {
    let selected = id.and_then(|id| {
        let label = page.article_title(id)?.clone();
        Some(FilterOption {
            value: id.to_string(),
            label,
        })
    });

    Box::pin(async move { Ok(selected.into_iter().collect()) })
}

impl Example {
    pub(crate) async fn article_suggestions(term: String) -> laravel::Result<Vec<Suggestion>> {
        Ok(Article::query()
            .filter(ArticleTranslation::title.contains(&term))
            .limit(10)
            .titles()
            .await?
            .into_iter()
            .map(|(value, caption)| Suggestion { value, caption })
            .collect())
    }
}

list_columns!(
    Example,
    id_column!(Example).read_only(),
    Column::new("date", "column.date", ColumnKind::Date)
        .orderable(|direction| direction.of(Example::date))
        .read_only(),
    Column::new("article", "column.article", ColumnKind::Relation).read_only(),
    Column::new("article_2", "column.article2", ColumnKind::Relation)
        .roles(&["su", "admin"])
        .read_only(),
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(ExampleTranslation::title))
        .read_only(),
    Column::new("slug", "column.slug", ColumnKind::Text)
        .orderable(|direction| direction.of(ExampleTranslation::slug))
        .read_only(),
    is_active_column!(Example).read_only(),
    SORT.orderable(|direction| direction.of(Example::sort))
        .writable(&cell_writer!(Example, sort, SortField)),
    Column::new("readonly", "column.readonly", ColumnKind::Readonly)
        .field("title")
        .orderable(|direction| direction.of(ExampleTranslation::title))
        .read_only(),
    Column::new("custom", "column.custom", ColumnKind::Custom)
        .field("title")
        .orderable(|direction| direction.of(ExampleTranslation::title))
        .class("w-3/12")
        .read_only(),
    Column::new("color", "column.color", ColumnKind::Color)
        .orderable(|direction| direction.of(Example::color))
        .read_only(),
    created_at_column!(Example).read_only(),
    updated_at_column!(Example).read_only(),
);

use std::collections::HashMap;

use laravel::db::{self, Builder};
use laravel::time::civil::Date;
use serde_json::{Value, json};

use super::{Example, ExampleTranslation};
use crate::admin_fields::SortField;
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, DateFilter, DateMode, Filter, FilterOption, FilterOptions, SORT, Suggestion,
    Thumbnails, cell_writer, list_columns, list_filters,
};
use crate::config::website_locales::WebsiteLocales;
use crate::field_spec::FieldSpec;
use crate::models::ArticleTranslation;

impl AdminSection for Example {
    const SECTION: &'static str = "examples";
    const PAGE_TITLE: &'static str = "Examples";

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Example::query().with(Example::translation).find_or_fail(id).await
    }

    fn title(&self) -> &str {
        &self.translation.title
    }

    fn attached_media(&self) -> Vec<u64> {
        [self.image_media_id, self.doc_media_id, self.image_crop_media_id]
            .into_iter()
            .flatten()
            .collect()
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }
}

#[derive(Default)]
pub struct ExamplesPage {
    thumbnails: Thumbnails,
    article_titles: HashMap<u64, String>,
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

fn article_options(page: &ExamplesPage) -> FilterOptions {
    let mut options: Vec<FilterOption> = page
        .article_titles
        .iter()
        .map(|(id, label)| FilterOption {
            value: id.to_string(),
            label: label.clone(),
        })
        .collect();
    options.sort_by(|a, b| (&a.label, &a.value).cmp(&(&b.label, &b.value)));

    Box::pin(async move { Ok(options) })
}

fn selected_article(page: &ExamplesPage, id: Option<u64>) -> FilterOptions {
    let selected = id.and_then(|id| {
        let label = page.article_titles.get(&id)?.clone();
        Some(FilterOption {
            value: id.to_string(),
            label,
        })
    });

    Box::pin(async move { Ok(selected.into_iter().collect()) })
}

impl AdminList for Example {
    type Filters = ExampleFilters;

    type Page = ExamplesPage;

    fn list_query(_user: &crate::models::AdminUser) -> Builder<Example> {
        let config = laravel::config();
        let primary = config.section::<WebsiteLocales>().primary.clone();

        Example::query()
            .join(
                "example_translations",
                ExampleTranslation::example_id.eq(Example::id) & ExampleTranslation::locale.eq(primary),
            )
            .with(Example::translation)
    }

    async fn list_page(examples: &[Example]) -> laravel::Result<ExamplesPage> {
        let article_titles = article_titles().get::<(u64, String)>().await?.into_iter().collect();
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
            thumbnails: Thumbnails::of(examples.iter().map(|example| example.image_media_id)).await?,
            article_titles,
            custom_titles,
        })
    }

    fn custom_titles(page: &ExamplesPage) -> &[String] {
        &page.custom_titles
    }

    fn cell(&self, key: &str, page: &ExamplesPage) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "date" => admin_list::calendar_date(self.date),
            "article" => json!(self.article_id.and_then(|id| page.article_titles.get(&id))),
            "article_2" => json!(self.article_2_id.and_then(|id| page.article_titles.get(&id))),
            "image" => page.thumbnails.cell(self.image_media_id),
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

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Example>> {
        Example::query().filter(Example::id.is_in(ids)).get().await
    }
}

fn article_titles() -> Builder {
    let config = laravel::config();
    let primary = &config.section::<WebsiteLocales>().primary;
    db::table("article_translations")
        .select((ArticleTranslation::article_id, ArticleTranslation::title))
        .filter(ArticleTranslation::locale.eq(primary))
}

impl Example {
    pub(crate) async fn article_suggestions(term: String) -> laravel::Result<Vec<Suggestion>> {
        Ok(article_titles()
            .filter(ArticleTranslation::title.contains(&term))
            .order_by(ArticleTranslation::title)
            .order_by(ArticleTranslation::article_id)
            .limit(10)
            .get::<(u64, String)>()
            .await?
            .into_iter()
            .map(|(value, caption)| Suggestion { value, caption })
            .collect())
    }
}

list_columns!(
    Example,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Example::id))
        .read_only(),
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
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Example::is_active))
        .read_only(),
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
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Example::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Example::updated_at))
        .read_only(),
);

use std::collections::HashMap;

use laravel::db::{self, Builder};
use laravel::model::update;
use laravel::time::civil::Date;
use serde::Serialize;
use serde_json::{Value, json};

use super::{Example, ExampleTranslation};
use crate::admin_list::{self, AdminList, FilterOption, ListChange, ListSection, Suggestion, Thumbnails};
use crate::config::admin_list::EXAMPLES;
use crate::config::website_locales::WebsiteLocales;
use crate::models::ArticleTranslation;

// Keep in step with the Admin UI's language while Admin Locale selection is pending (#21).
const ADMIN_LOCALE: &str = "en";

#[derive(Default)]
pub struct ExamplesPage {
    thumbnails: Thumbnails,
    article_titles: HashMap<u64, String>,
    custom_titles: Vec<String>,
}

/// The Examples list's filters, as the query string carries them.
#[laravel::query]
#[derive(Serialize)]
pub struct ExampleFilters {
    #[validate(min_value(1), max_value(9223372036854775807))]
    article_id: Option<u64>,
    #[validate(min_value(1), max_value(9223372036854775807))]
    article_2_id: Option<u64>,
    from_date: Option<Date>,
    to_date: Option<Date>,
    sort: Option<i32>,
    #[validate(max_length(255))]
    title: Option<String>,
    #[validate(max_length(255))]
    slug: Option<String>,
}

impl AdminList for Example {
    const LIST: &'static ListSection = &EXAMPLES;

    type Filters = ExampleFilters;

    type Page = ExamplesPage;

    fn list_query() -> Builder<Example> {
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
            .filter(ExampleTranslation::locale.eq(ADMIN_LOCALE))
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

    fn filter(query: Builder<Example>, key: &str, filters: &ExampleFilters) -> Builder<Example> {
        match key {
            "article_id" => query.filter(filters.article_id.map(|id| Example::article_id.eq(id))),
            "article_2_id" => query.filter(filters.article_2_id.map(|id| Example::article_2_id.eq(id))),
            "from_date" => query.filter(filters.from_date.map(|date| Example::date.ge(date))),
            "to_date" => query.filter(filters.to_date.map(|date| Example::date.le(date))),
            "sort" => query.filter(filters.sort.map(|sort| Example::sort.eq(sort))),
            "title" => query.filter(
                filters
                    .title
                    .as_deref()
                    .map(|title| ExampleTranslation::title.contains(title)),
            ),
            "slug" => query.filter(
                filters
                    .slug
                    .as_deref()
                    .map(|slug| ExampleTranslation::slug.contains(slug)),
            ),
            _ => query,
        }
    }

    async fn filter_options(
        key: &str,
        page: &ExamplesPage,
        filters: &ExampleFilters,
    ) -> laravel::Result<Vec<FilterOption>> {
        let mut options = Vec::new();
        match key {
            "article_id" => {
                options.extend(page.article_titles.iter().map(|(id, label)| FilterOption {
                    value: id.to_string(),
                    label: label.clone(),
                }));
                options.sort_by(|a, b| (&a.label, &a.value).cmp(&(&b.label, &b.value)));
            }
            "article_2_id" => {
                if let Some(id) = filters.article_2_id
                    && let Some(label) = page.article_titles.get(&id)
                {
                    options.push(FilterOption {
                        value: id.to_string(),
                        label: label.clone(),
                    });
                }
            }
            _ => {}
        }
        Ok(options)
    }

    async fn suggestions(key: &str, term: &str) -> laravel::Result<Vec<Suggestion>> {
        if key != "article_2_id" {
            return Ok(Vec::new());
        }
        Ok(article_titles()
            .filter(ArticleTranslation::title.contains(term))
            .order_by(ArticleTranslation::title)
            .order_by(ArticleTranslation::article_id)
            .limit(10)
            .get::<(u64, String)>()
            .await?
            .into_iter()
            .map(|(value, caption)| Suggestion { value, caption })
            .collect())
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

    async fn change(mut self, change: ListChange) -> laravel::Result<()> {
        match change {
            ListChange::IsActive(is_active) => update!(self { is_active: is_active }).await?,
            ListChange::TopMenu(_) => laravel::abort!(403),
            ListChange::Sort(sort) => update!(self { sort: sort }).await?,
            ListChange::Value(_) => laravel::abort!(403),
            ListChange::Domain(_) => laravel::abort!(403),
            ListChange::Description(_) => laravel::abort!(403),
            ListChange::Name(_) => laravel::abort!(403),
            ListChange::DisplayName(_) => laravel::abort!(403),
            ListChange::Level(_) => laravel::abort!(403),
        };

        Ok(())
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

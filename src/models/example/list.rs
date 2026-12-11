use std::collections::{BTreeSet, HashMap};

use laravel::db::{self, Builder};
use laravel::model::update;
use serde::Serialize;
use serde_json::{Value, json};

use super::{Example, ExampleTranslation};
use crate::admin_list::{self, AdminList, ListChange, ListSection, Thumbnails};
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
        if examples.is_empty() {
            return Ok(ExamplesPage::default());
        }

        let custom_titles = ExampleTranslation::query()
            .filter(ExampleTranslation::locale.eq(ADMIN_LOCALE))
            .order_by(ExampleTranslation::example_id)
            .pluck(ExampleTranslation::title)
            .await?;

        Ok(ExamplesPage {
            thumbnails: Thumbnails::of(examples.iter().map(|example| example.image_media_id)).await?,
            article_titles: related_article_titles(examples).await?,
            custom_titles,
        })
    }

    fn custom_titles(page: &ExamplesPage) -> &[String] {
        &page.custom_titles
    }

    fn filter(query: Builder<Example>, key: &str, filters: &ExampleFilters) -> Builder<Example> {
        match key {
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
            ListChange::Sort(sort) => update!(self { sort: sort }).await?,
        };

        Ok(())
    }

    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Example>> {
        Example::query().filter(Example::id.is_in(ids)).get().await
    }
}

async fn related_article_titles(examples: &[Example]) -> laravel::Result<HashMap<u64, String>> {
    let ids: BTreeSet<u64> = examples
        .iter()
        .flat_map(|example| [example.article_id, example.article_2_id])
        .flatten()
        .collect();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let config = laravel::config();
    let primary = &config.section::<WebsiteLocales>().primary;
    Ok(db::table("article_translations")
        .select((ArticleTranslation::article_id, ArticleTranslation::title))
        .filter(ArticleTranslation::article_id.is_in(ids) & ArticleTranslation::locale.eq(primary))
        .get::<(u64, String)>()
        .await?
        .into_iter()
        .collect())
}

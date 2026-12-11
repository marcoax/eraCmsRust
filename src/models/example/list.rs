use laravel::db::Builder;
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use super::{Example, ExampleTranslation};
use crate::admin_list::{self, AdminList, ListChange, ListSection, Thumbnails};
use crate::config::admin_list::EXAMPLES;
use crate::config::website_locales::WebsiteLocales;
use crate::models::Article;

/// What a page of the Examples list reads once: its thumbnails, and the titles of every Example the `custom` cell
/// lists, as the eraCms PHP demo view.
pub struct ExamplesPage {
    thumbnails: Thumbnails,
    titles: Vec<String>,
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

/// The Examples list reads each Example with its own text in the Primary Locale, which its title and slug filter and
/// order on, and its two related Articles with theirs.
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
            .with((
                Example::translation,
                Example::article.with(Article::translation),
                Example::article_2.with(Article::translation),
            ))
    }

    async fn list_page(examples: &[Example]) -> laravel::Result<ExamplesPage> {
        let config = laravel::config();
        let primary = &config.section::<WebsiteLocales>().primary;
        let titles = ExampleTranslation::query()
            .filter(ExampleTranslation::locale.eq(primary))
            .order_by(ExampleTranslation::example_id)
            .get()
            .await?
            .into_iter()
            .map(|translation| translation.title)
            .collect();

        Ok(ExamplesPage {
            thumbnails: Thumbnails::of(examples.iter().map(|example| example.image_media_id)).await?,
            titles,
        })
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
            "article" => json!(self.article.as_ref().map(|article| &article.translation.title)),
            "article_2" => json!(self.article_2.as_ref().map(|article| &article.translation.title)),
            "image" => page.thumbnails.cell(self.image_media_id),
            "title" | "readonly" => json!(self.translation.title),
            "custom" => json!({ "value": self.translation.title, "titles": page.titles }),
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

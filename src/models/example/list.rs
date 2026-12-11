use laravel::db::{Builder, Order};
use laravel::model::update;
use serde::Serialize;
use serde_json::{Value, json};

use super::{Example, ExampleTranslation};
use crate::admin_list::{AdminList, Direction, ListChange, ListSection};
use crate::config::admin_list::EXAMPLES;
use crate::config::website_locales::WebsiteLocales;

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
/// order on.
impl AdminList for Example {
    const LIST: &'static ListSection = &EXAMPLES;

    type Filters = ExampleFilters;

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

    fn order(key: &str, direction: Direction) -> Option<Order> {
        Some(match key {
            "id" => direction.of(Example::id),
            "title" => direction.of(ExampleTranslation::title),
            "slug" => direction.of(ExampleTranslation::slug),
            "is_active" => direction.of(Example::is_active),
            "sort" => direction.of(Example::sort),
            _ => return None,
        })
    }

    fn cell(&self, key: &str) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "title" => json!(self.translation.title),
            "slug" => json!(self.translation.slug),
            "is_active" => json!(self.is_active),
            "sort" => json!(self.sort),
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

use std::cmp::Reverse;
use std::collections::HashMap;

use laravel::db::Builder;
use laravel::model::update;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use super::{Article, ArticleTranslation};
use crate::admin_list::{self, AdminList, FilterOption, ListChange, Thumbnails};
use crate::config::website_locales::WebsiteLocales;

/// The Articles list's filters, as the query string carries them.
#[laravel::query]
#[derive(Serialize)]
pub struct ArticleFilters {
    parent_id: Option<u64>,
    #[validate(max_value(1))]
    is_active: Option<u8>,
    #[validate(max_length(255))]
    title: Option<String>,
    #[validate(max_length(255))]
    slug: Option<String>,
    sort: Option<i32>,
}

/// The Articles list reads each Article with its text in the Primary Locale, which its title and slug filter and
/// order on.
impl AdminList for Article {
    type CellInput = crate::http::handlers::admin::list_changes::ListCellChange;
    type Filters = ArticleFilters;

    type Page = Thumbnails;

    fn list_query(_user: &crate::models::AdminUser) -> Builder<Article> {
        let config = laravel::config();
        let primary = config.section::<WebsiteLocales>().primary.clone();

        Article::query()
            .join(
                "article_translations",
                ArticleTranslation::article_id.eq(Article::id) & ArticleTranslation::locale.eq(primary),
            )
            .with((Article::translation, Article::parent.with(Article::translation)))
    }

    async fn list_page(articles: &[Article]) -> laravel::Result<Thumbnails> {
        Thumbnails::of(articles.iter().map(|article| article.image_media_id)).await
    }

    fn filter(query: Builder<Article>, key: &str, filters: &ArticleFilters) -> Builder<Article> {
        match key {
            "parent_id" => query.filter(filters.parent_id.map(|parent_id| Article::parent_id.eq(parent_id))),
            "is_active" => query.filter(filters.is_active.map(|is_active| Article::is_active.eq(is_active == 1))),
            "title" => query.filter(
                filters
                    .title
                    .as_deref()
                    .map(|title| ArticleTranslation::title.contains(title)),
            ),
            "slug" => query.filter(
                filters
                    .slug
                    .as_deref()
                    .map(|slug| ArticleTranslation::slug.contains(slug)),
            ),
            "sort" => query.filter(filters.sort.map(|sort| Article::sort.eq(sort))),
            _ => query,
        }
    }

    /// Only the Articles that have children can be chosen as the parent filter.
    async fn filter_options(
        key: &str,
        _page: &Thumbnails,
        _filters: &ArticleFilters,
    ) -> laravel::Result<Vec<FilterOption>> {
        if key != "parent_id" {
            return Ok(Vec::new());
        }
        let parents = Article::with_translation().has(Article::children).get().await?;
        let mut options: Vec<FilterOption> = parents
            .into_iter()
            .map(|parent| FilterOption {
                value: parent.id.to_string(),
                label: parent.translation.title.clone(),
            })
            .collect();
        options.sort_by(|first, second| first.label.cmp(&second.label));

        Ok(options)
    }

    fn cell(&self, key: &str, thumbnails: &Thumbnails) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "image" => thumbnails.cell(self.image_media_id),
            "parent" => json!(self.parent.as_ref().map(|parent| &parent.translation.title)),
            "title" => json!(self.translation.title),
            "slug" => json!(self.translation.slug),
            "is_active" => json!(self.is_active),
            "top_menu" => json!(self.top_menu),
            "sort" => json!(self.sort),
            "created_at" => admin_list::date(&self.created_at)?,
            "updated_at" => admin_list::date(&self.updated_at)?,
            _ => Value::Null,
        })
    }

    async fn change(mut self, change: ListChange) -> laravel::Result<()> {
        match change {
            ListChange::IsActive(is_active) => update!(self { is_active: is_active }).await?,
            ListChange::TopMenu(top_menu) => update!(self { top_menu: top_menu }).await?,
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

    /// Children before their parents, so that a whole selected branch can go.
    async fn selected(ids: &[u64]) -> laravel::Result<Vec<Article>> {
        let articles = Article::query().filter(Article::id.is_in(ids)).get().await?;

        Ok(children_first(articles))
    }
}

/// Orders the selection deepest first, counting only selected ancestors, so each parent comes after its selected children.
fn children_first(mut articles: Vec<Article>) -> Vec<Article> {
    let parents: HashMap<u64, Option<u64>> = articles.iter().map(|article| (article.id, article.parent_id)).collect();
    let depth = |mut id: u64| {
        let mut depth = 0;
        while let Some(Some(parent_id)) = parents.get(&id) {
            if !parents.contains_key(parent_id) || depth >= parents.len() {
                break;
            }
            depth += 1;
            id = *parent_id;
        }
        depth
    };

    articles.sort_by_cached_key(|article| Reverse(depth(article.id)));

    articles
}

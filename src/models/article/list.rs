use std::cmp::Reverse;
use std::collections::HashMap;

use laravel::db::Builder;
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use super::{Article, ArticleHasChildren, ArticleTranslation};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, Column, ColumnKind, FilterOption, SORT, Thumbnails, cell_writer, list_columns,
};
use crate::config::website_locales::WebsiteLocales;
use crate::field_spec::FieldSpec;

impl AdminSection for Article {
    const SECTION: &'static str = "articles";
    const PAGE_TITLE: &'static str = "Pages";

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }

    async fn find_with_title(id: u64) -> laravel::Result<Self> {
        Article::with_translation().find_or_fail(id).await
    }

    fn title(&self) -> &str {
        &self.translation.title
    }

    fn attached_media(&self) -> Vec<u64> {
        [self.image_media_id, self.doc_media_id].into_iter().flatten().collect()
    }

    async fn delete_record(self) -> laravel::Result<()> {
        self.delete().await
    }

    fn refused_deletion(error: &laravel::Error) -> Option<&'static str> {
        error.is::<ArticleHasChildren>().then_some("list.hasChildren")
    }
}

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
            "is_active" => admin_list::filter_status(query, filters.is_active),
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

list_columns!(
    Article,
    Column::new("id", "column.id", ColumnKind::Text)
        .orderable(|direction| direction.of(Article::id))
        .read_only(),
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("parent", "column.parent", ColumnKind::Relation).read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(ArticleTranslation::title))
        .class("w-2/12")
        .read_only(),
    Column::new("slug", "column.slug", ColumnKind::Text)
        .orderable(|direction| direction.of(ArticleTranslation::slug))
        .read_only(),
    Column::new("is_active", "column.isActive", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Article::is_active))
        .writable(&cell_writer!(Article, is_active, BooleanField)),
    Column::new("top_menu", "column.topMenu", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Article::top_menu))
        .writable(&cell_writer!(Article, top_menu, BooleanField)),
    SORT.orderable(|direction| direction.of(Article::sort))
        .writable(&cell_writer!(Article, sort, SortField)),
    Column::new("created_at", "column.createdAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Article::created_at))
        .read_only(),
    Column::new("updated_at", "column.updatedAt", ColumnKind::Date)
        .orderable(|direction| direction.of(Article::updated_at))
        .read_only(),
);

use std::cmp::Reverse;
use std::collections::HashMap;

use laravel::db::Builder;
use laravel::model::Column as ModelColumn;
use laravel::prelude::*;
use serde_json::{Value, json};

use super::{Article, ArticleHasChildren, ArticleHomeProtected, ArticleTranslation};
use crate::admin_fields::{BooleanField, SortField};
use crate::admin_form::AdminSection;
use crate::admin_list::{
    self, AdminList, CellSave, CellWriter, Column, ColumnKind, ExportColumn, Filter, FilterOption, SORT, Thumbnails,
    cell_writer, created_at_column, id_column, is_active_column, list_columns, list_filters, updated_at_column,
};
use crate::field_spec::FieldSpec;
use crate::models::{Translated, TranslationBuilder};

impl AdminSection for Article {
    const SECTION: &'static str = "articles";
    const PAGE_TITLE: &'static str = "Pages";
    const ATTACHED_MEDIA: &'static [ModelColumn<Self, Option<u64>>] = &[Article::image_media_id, Article::doc_media_id];
    const TRANSLATION: Option<Translated<Self>> = Some(Translated::RECORD);

    fn field_spec() -> FieldSpec {
        super::fields::field_spec()
    }

    fn id(&self) -> u64 {
        self.id
    }

    fn refused_deletion(error: &laravel::Error) -> Option<&'static str> {
        if error.is::<ArticleHomeProtected>() {
            Some("list.homeProtected")
        } else {
            error.is::<ArticleHasChildren>().then_some("list.hasChildren")
        }
    }
}

list_filters!(
    #[laravel::query]
    Article,
    ArticleFilters,
    parent_id: u64 => Filter::relation(
        "column.parent",
        |query, parent_id| query.filter(Article::parent_id.eq(parent_id)),
        |_, _| Box::pin(parent_options()),
    ),
    #[validate(max_value(1))]
    is_active: u8 => Filter::active_status("column.isActive"),
    #[validate(max_length(255))]
    title: String => Filter::text("column.title", |query, title| {
        query.filter(ArticleTranslation::title.contains(title))
    }),
    #[validate(max_length(255))]
    slug: String => Filter::text("column.slug", |query, slug| {
        query.filter(ArticleTranslation::slug.contains(slug))
    }),
    sort: i32 => Filter::number("column.sort", |query, sort| query.filter(Article::sort.eq(sort))),
);

/// The Articles list reads each Article with its text in the Primary Locale, which its title and slug filter and
/// order on.
impl AdminList for Article {
    type Filters = ArticleFilters;

    type Page = Thumbnails;
    const THUMBNAIL: ModelColumn<Self, Option<u64>> = Article::image_media_id;
    const EXPORT_COLUMNS: &'static [ExportColumn<Self>] = &[
        ExportColumn::integer("id", |article| article.id),
        ExportColumn::text("parent", |article| {
            article.parent.as_ref().map(|parent| parent.translation.title.clone())
        }),
        ExportColumn::text("Title", |article| Some(article.translation.title.clone())),
        ExportColumn::text("Slug", |article| article.translation.slug.clone()),
        ExportColumn::text("Sort", |article| Some(article.sort.to_string())),
    ];

    fn list_query(_user: &crate::models::AdminUser) -> Builder<Article> {
        Article::query()
            .join_translation()
            .with(Article::parent.with(Article::translation))
    }

    fn cell(&self, key: &str, thumbnails: &Thumbnails) -> laravel::Result<Value> {
        Ok(match key {
            "id" => json!(self.id),
            "image" => thumbnails.cell(self),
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

impl Article {
    /// The Active switch refuses to deactivate Home once active, through the model's update hook.
    pub(crate) fn save_active(self, active: bool, _: crate::models::AdminUser) -> CellSave {
        Box::pin(async move {
            let mut article = self;
            laravel::model::update!(article { is_active: active }).await
        })
    }
}

async fn parent_options() -> laravel::Result<Vec<FilterOption>> {
    let parents = Article::query().has(Article::children).titles().await?;

    Ok(parents
        .into_iter()
        .map(|(id, label)| FilterOption {
            value: id.to_string(),
            label,
        })
        .collect())
}

/// Deepest first, counting only selected ancestors.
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
    id_column!(Article).read_only(),
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("parent", "column.parent", ColumnKind::Relation).read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(ArticleTranslation::title))
        .class("w-2/12")
        .read_only(),
    Column::new("slug", "column.slug", ColumnKind::Text)
        .orderable(|direction| direction.of(ArticleTranslation::slug))
        .read_only(),
    is_active_column!(Article).writable(&CellWriter {
        target: "is_active",
        field: BooleanField,
        save: Article::save_active
    }),
    Column::new("top_menu", "column.topMenu", ColumnKind::Boolean)
        .orderable(|direction| direction.of(Article::top_menu))
        .writable(&cell_writer!(Article, top_menu, BooleanField)),
    SORT.orderable(|direction| direction.of(Article::sort))
        .writable(&cell_writer!(Article, sort, SortField)),
    created_at_column!(Article).read_only(),
    updated_at_column!(Article).read_only(),
);

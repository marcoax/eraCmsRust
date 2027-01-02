use std::collections::HashSet;

use laravel::db::{Builder, Selection};
use laravel::model::{Column, Model};
use laravel::validation::InvalidInput;

use super::{Article, ArticleTranslation, HOME_SLUG};
use crate::admin_form::{FieldKind, parent_tree_with};
use crate::config::website_locales::WebsiteLocales;
use crate::models::{HasTree, NodeTitle, TreeBuilder, TreeNode};

impl HasTree for Article {
    const MISSING_PARENT: &'static str = "form.invalidParent";
    const PARENT_CYCLE: &'static str = "form.parentCycle";

    fn id_column() -> Column<Self, u64> {
        Self::id
    }

    fn parent_column() -> Column<Self, Option<u64>> {
        Self::parent_id
    }

    fn node_id(&self) -> u64 {
        self.id
    }

    fn tree_query() -> Builder<Self> {
        Self::query()
    }

    fn sort_position() -> Option<Selection> {
        Some(Self::sort.into())
    }
}

pub(super) async fn sort_after_children_of(parent_id: Option<u64>) -> laravel::Result<i32> {
    let siblings = match parent_id {
        Some(parent_id) => Article::query().children_of(parent_id),
        None => Article::query().roots(),
    };
    let last: Option<i32> = siblings.max(Article::sort).await?;

    let Some(last) = last else {
        return Ok(0);
    };

    last.checked_add(1)
        .ok_or_else(|| InvalidInput::new().with("sort", "form.siblingSortUnavailable").into())
}

/// The parent tree of every Article, read with one query, with Home disabled.
pub(super) async fn parent_tree(current: Option<u64>) -> laravel::Result<FieldKind> {
    let config = laravel::config();
    let locales = config.section::<WebsiteLocales>();
    type Row = (u64, Option<u64>, Option<i32>, Option<String>, bool);
    let query = Article::query()
        .left_join(
            ArticleTranslation::META.table,
            ArticleTranslation::article_id.eq(Article::id) & ArticleTranslation::locale.eq(&locales.primary),
        )
        .select_column(Article::id)
        .order_by(ArticleTranslation::title)
        .order_by(Article::id);
    let rows: Vec<Row> = query
        .select((
            Article::id,
            Article::parent_id,
            Article::sort,
            ArticleTranslation::title,
            laravel::db::raw!("EXISTS (SELECT 1 FROM article_translations AS t WHERE t.article_id = articles.id AND t.slug = {HOME_SLUG})").alias("has_home_slug"),
        ))
        .get()
        .await?;
    let mut disabled = HashSet::new();
    let nodes: Vec<TreeNode<NodeTitle>> = rows
        .into_iter()
        .map(|(id, parent_id, position, title, has_home_slug)| {
            if parent_id.is_none() && has_home_slug {
                disabled.insert(id);
            }
            TreeNode {
                id,
                parent_id,
                data: NodeTitle {
                    title,
                    sibling_key: Some((position, id)),
                },
            }
        })
        .collect();

    Ok(parent_tree_with(&nodes, current, disabled))
}

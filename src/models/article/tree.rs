use laravel::db::{Builder, Selection};
use laravel::model::Column;
use laravel::validation::InvalidInput;

use super::Article;
use crate::models::{HasTree, TreeBuilder};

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

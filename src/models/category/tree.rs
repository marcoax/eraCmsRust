use laravel::db::{Builder, Selection};
use laravel::model::Column;

use super::Category;
use crate::models::HasTree;

impl HasTree for Category {
    const MISSING_PARENT: &'static str = "form.invalidCategory";
    const PARENT_CYCLE: &'static str = "form.categoryCycle";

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

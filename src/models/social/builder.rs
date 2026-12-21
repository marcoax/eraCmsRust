use laravel::model::Column;

use super::Social;
use crate::models::{HasActiveStatus, HasSortPosition};

impl HasActiveStatus for Social {
    fn active_column() -> Column<Self, bool> {
        Self::is_active
    }
}

impl HasSortPosition for Social {
    fn sort_column() -> Column<Self, Option<i32>> {
        Self::sort
    }
}

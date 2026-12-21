use laravel::model::Column;

use super::Metric;
use crate::models::{HasActiveStatus, HasSortPosition};

impl HasActiveStatus for Metric {
    fn active_column() -> Column<Self, bool> {
        Self::is_active
    }
}

impl HasSortPosition for Metric {
    fn sort_column() -> Column<Self, Option<i32>> {
        Self::sort
    }
}

use laravel::model::Column;

use super::Widget;
use crate::models::HasActiveStatus;

impl HasActiveStatus for Widget {
    fn active_column() -> Column<Self, bool> {
        Self::is_active
    }
}

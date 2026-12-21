use laravel::model::Column;

use super::Article;
use crate::models::HasActiveStatus;

impl HasActiveStatus for Article {
    fn active_column() -> Column<Self, bool> {
        Self::is_active
    }
}

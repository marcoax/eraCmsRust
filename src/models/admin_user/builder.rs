use laravel::model::Column;

use super::AdminUser;
use crate::models::HasActiveStatus;

impl HasActiveStatus for AdminUser {
    fn active_column() -> Column<Self, bool> {
        Self::is_active
    }
}

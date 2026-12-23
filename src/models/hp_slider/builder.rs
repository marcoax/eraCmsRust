use laravel::model::Column;

use super::HpSlider;
use crate::models::HasActiveStatus;

impl HasActiveStatus for HpSlider {
    fn active_column() -> Column<Self, bool> {
        Self::is_active
    }
}

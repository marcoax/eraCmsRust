use laravel::db::Builder;
use laravel::model::Column;

use super::Domain;
use crate::models::{HasActiveStatus, StatusBuilder};

impl HasActiveStatus for Domain {
    fn active_column() -> Column<Self, bool> {
        Self::is_active
    }
}

impl Domain {
    /// The active values of one Domain, as eraCms PHP `DomainBuilder::byDomain()`.
    pub fn by_domain(domain: &str) -> Builder<Domain> {
        Domain::query().filter(Domain::domain.eq(domain)).active()
    }
}

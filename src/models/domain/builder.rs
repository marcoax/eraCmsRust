use laravel::db::Builder;
use laravel::model::Column;

use super::Domain;
use crate::models::{HasActiveStatus, StatusBuilder};

impl HasActiveStatus for Domain {
    fn active_column() -> Column<Self, bool> {
        Self::is_active
    }
}

pub trait DomainBuilder {
    /// The active values of one Domain, as eraCms PHP `DomainBuilder::byDomain()`.
    fn by_domain(self, domain: &str) -> Self;
}

impl DomainBuilder for Builder<Domain> {
    fn by_domain(self, domain: &str) -> Self {
        self.filter(Domain::domain.eq(domain)).active()
    }
}

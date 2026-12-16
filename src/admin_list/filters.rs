//! The search bar: its filters, their kinds, and the options and suggestions they offer.

use std::pin::Pin;

use serde::Serialize;

use super::ListSection;
use super::actions::allows;
use crate::models::AdminUser;

pub type Suggestions = Pin<Box<dyn Future<Output = laravel::Result<Vec<Suggestion>>> + Send>>;

/// A filter of the search bar, as an entry of PHP `field_searchable`.
pub struct SearchField {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: FilterKind,
    /// The roles that may filter by it, as PHP `roles`; empty for all.
    pub roles: &'static [&'static str],
}

#[derive(Clone, Copy)]
pub enum FilterKind {
    /// Rows whose value contains the text.
    Text,
    /// Rows whose value equals the number.
    Number,
    /// One of fixed options, whose labels are Label keys.
    Select(&'static [(&'static str, &'static str)]),
    /// One of the records the section offers through `AdminList::filter_options`.
    Relation,
    Suggest(fn(String) -> Suggestions),
    DateRange,
    Distinct,
}

#[derive(Serialize)]
pub struct FilterOption {
    pub value: String,
    pub label: String,
}

#[derive(Serialize)]
pub struct Suggestion {
    pub value: u64,
    pub caption: String,
}

impl ListSection {
    /// The filters the Admin User may use, as PHP `AdminSectionConfig::searchableFields`.
    pub fn search_for(&self, admin_user: &AdminUser) -> Vec<&SearchField> {
        self.search
            .iter()
            .filter(|field| allows(field.roles, admin_user))
            .collect()
    }
}

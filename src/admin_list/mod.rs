//! The one list every Admin Section is drawn with, as eraCms PHP `AdminList` and `AdminListData`: the section's entry
//! in the central list configuration (`config::admin_list`) decides its filters and actions, the model declares its
//! columns with `list_columns!`, and the section supplies its typed query and filter mappings through `AdminList`.
//!
//! Requested sort and filter keys select only mappings declared by the section configuration.

mod actions;
mod columns;
mod filters;
mod sections;

use laravel::db::Builder;
use laravel::http::QueryInput;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

pub use actions::{ActionAvailability, Actions};
pub use columns::{
    CellSave, CellWriter, Column, ColumnBinding, ColumnKind, Direction, ListColumns, ListSort, MobileRole, SORT,
    Thumbnails, calendar_date, date,
};
pub(crate) use columns::{cell_writer, list_columns};
pub use filters::{FilterKind, FilterOption, SearchField, Suggestion, Suggestions};
pub use sections::{FormUrls, ListSection, SectionMenu, SectionRoutes, Sections, TopBar};

use crate::admin_form::AdminSection;
use crate::models::{AdminUser, HasActiveStatus, StatusBuilder};

/// What an Admin Section supplies to the one list of `handlers::admin::lists`: its configuration entry and the typed
/// queries and values behind its keys.
pub trait AdminList: AdminSection + ListColumns {
    /// The section's filters, as the query string carries them.
    type Filters: QueryInput + DeserializeOwned + Serialize + Send + Sync;

    /// What the cells of a page read beyond their own record, loaded once per page whatever its number of rows.
    type Page: Send + Sync;

    /// Every record the list may show, with what its cells read loaded.
    fn list_query(user: &AdminUser) -> Builder<Self>;

    /// Loads what the cells of `records`, one page of the list, share.
    fn list_page(records: &[Self]) -> impl Future<Output = laravel::Result<Self::Page>> + Send;

    fn custom_titles(_page: &Self::Page) -> &[String] {
        &[]
    }

    /// Narrows by the filter `key` of the configuration entry.
    fn filter(query: Builder<Self>, key: &str, filters: &Self::Filters) -> Builder<Self>;

    /// The relation options or the selected suggestion of filter `key`.
    fn filter_options(
        _key: &str,
        _page: &Self::Page,
        _filters: &Self::Filters,
    ) -> impl Future<Output = laravel::Result<Vec<FilterOption>>> + Send {
        async { Ok(Vec::new()) }
    }

    /// The value of the column `key` in the record's row.
    fn cell(&self, key: &str, page: &Self::Page) -> laravel::Result<Value>;

    /// The selected records still there, in the order they can be deleted.
    fn selected(ids: &[u64]) -> impl Future<Output = laravel::Result<Vec<Self>>> + Send;
}

pub(crate) fn filter_status<T>(query: Builder<T>, status: Option<u8>) -> Builder<T>
where
    T: HasActiveStatus,
{
    match status {
        Some(1) => query.active(),
        Some(_) => query.inactive(),
        None => query,
    }
}

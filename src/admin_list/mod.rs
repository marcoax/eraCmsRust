//! The one list every Admin Section is drawn with: the section's entry in the central list configuration
//! (`config::admin_list`) decides its filters and actions, the model declares its columns with `list_columns!` and its
//! filters with `list_filters!`, and the section supplies its typed queries through `AdminList`.
//!
//! Requested sort and filter keys select only mappings declared by the section configuration.

mod actions;
mod columns;
pub mod export;
mod filters;
mod sections;

use laravel::db::Builder;
use laravel::http::QueryInput;
use laravel::model::Column as ModelColumn;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

pub use actions::{
    AccessRefused, ActionAvailability, Actions, COPY_SOURCE, FormView, FormViews, MediaTab, SectionAccess,
};
pub use columns::{
    CellSave, CellWriter, Column, ColumnBinding, ColumnKind, Direction, ListColumns, ListSort, MobileRole, SORT,
    Thumbnails, calendar_date, date, today,
};
pub(crate) use columns::{
    cell_writer, created_at_column, id_column, is_active_column, list_columns, updated_at_column,
};
pub use export::ExportColumn;
pub(crate) use filters::{DateFilter, DateMode, Filter, FilterOperation, FilterOptions, list_filters};
pub use filters::{FilterKind, FilterOption, NoFilters, SearchField, Suggestion, Suggestions};
pub use sections::{DashboardGroup, FormUrls, ListSection, SectionMenu, SectionRoutes, Sections, TopBar};

use crate::admin_form::{AdminSection, model_query};
use crate::models::{AdminUser, HasActiveStatus, StatusBuilder, translated};

/// What an Admin Section supplies to the one list of `handlers::admin::lists`: its configuration entry and the typed
/// queries and values behind its keys.
pub trait AdminList: AdminSection + ListColumns {
    /// The section's filters, as the query string carries them: `list_filters!` generates them, or [`NoFilters`].
    type Filters: QueryInput + DeserializeOwned + Serialize + Send + Sync;

    /// What the cells of a page read beyond their own record: `()`, [`Thumbnails`], or the section's own [`ListPage`].
    type Page: ListPage<Self>;

    /// The Attached Media whose image the list shows. A section with several must choose one: the build fails when a
    /// list with [`Thumbnails`] does not.
    const THUMBNAIL: ModelColumn<Self, Option<u64>> = only_attached_media(Self::ATTACHED_MEDIA);

    /// The columns of the downloaded list, in order; a section without any cannot be exported.
    const EXPORT_COLUMNS: &'static [ExportColumn<Self>] = &[];

    /// Every record the list may show, with what its cells read loaded. By default, those of a section with
    /// `AdminSection::TRANSLATION` that have a Primary Locale translation, joined for filters and ordering.
    fn list_query(_user: &AdminUser) -> Builder<Self> {
        (const { translated(Self::TRANSLATION) }.join)(model_query::<Self>())
    }

    fn custom_titles(_page: &Self::Page) -> &[String] {
        &[]
    }

    /// The value of the column `key` in the record's row.
    fn cell(&self, key: &str, page: &Self::Page) -> laravel::Result<Value>;

    /// Where `impersonator` starts to impersonate the record; `None` leaves the action out of its row. Asked of a section
    /// whose `can_impersonate` allows `impersonator`.
    fn impersonation_url(&self, _impersonator: &AdminUser, _impersonating: bool) -> laravel::Result<Option<String>> {
        Ok(None)
    }

    /// The selected records still there, in the order they can be deleted.
    fn selected(ids: &[u64]) -> impl Future<Output = laravel::Result<Vec<Self>>> + Send {
        model_query::<Self>().find_many(ids)
    }
}

/// What the cells of one page of the list of `S` share, loaded once whatever its number of rows.
pub trait ListPage<S>: Sized + Send + Sync {
    fn load(records: &[S]) -> impl Future<Output = laravel::Result<Self>> + Send;
}

impl<S: Sync> ListPage<S> for () {
    async fn load(_: &[S]) -> laravel::Result<()> {
        Ok(())
    }
}

const fn only_attached_media<S>(columns: &[ModelColumn<S, Option<u64>>]) -> ModelColumn<S, Option<u64>> {
    match columns {
        [column] => *column,
        _ => panic!("AdminList::THUMBNAIL must name the image: ATTACHED_MEDIA does not have exactly one column"),
    }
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

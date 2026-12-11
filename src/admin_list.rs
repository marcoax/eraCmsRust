//! The one list every Admin Section is drawn with, as eraCms PHP `AdminList` and `AdminListData`: the section's entry
//! in the central list configuration (`config::admin_list`) decides its columns, filters and actions, and the section
//! supplies the typed queries behind them through `AdminList`.
//!
//! A configuration key reaches SQL only through the section's own mapping of it: a key the entry does not declare is
//! never handed to the section, and a declared key the section does not map changes nothing.

use laravel::db::{Builder, Decode, Order};
use laravel::http::QueryInput;
use laravel::model::Column as ModelColumn;
use laravel::time::{Dates, Timestamp};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::admin_form::AdminSection;

const DATE_FORMAT: &str = "%d/%m/%Y";
/// The timezone of the eraCms PHP admin, whose dates the list shows.
const TIME_ZONE: &str = "Europe/Rome";

/// A section's entry in the central list configuration, as one `section.*` of eraCms PHP `config/eraCms/admin/list.php`.
pub struct ListSection {
    pub columns: &'static [Column],
    /// PHP `field_searchable`, in the order the search bar shows them.
    pub search: &'static [SearchField],
    pub actions: Actions,
    /// The order when the Admin User chose none, as PHP `orderBy`; `id` always follows as the tie breaker.
    pub default_order: &'static [(&'static str, Direction)],
    /// The page sizes the list offers: any other asks for the default.
    pub page_sizes: &'static [u64],
    pub default_page_size: u64,
    /// The roles that may open the section, as PHP `roles`: carried, not enforced yet (#110).
    pub roles: &'static [&'static str],
}

/// A list column, as an entry of PHP `field`.
pub struct Column {
    pub key: &'static str,
    /// The Label key of its header, translated by the page.
    pub label: &'static str,
    pub kind: ColumnKind,
    pub class: Option<&'static str>,
    pub orderable: bool,
    pub editable: bool,
    pub mobile: MobileRole,
}

/// A Column Kind: how a column draws its cell, each drawn by the generic `Admin/List` page.
#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnKind {
    Text,
    Relation,
    Boolean,
    /// A text input saving the value from the list.
    Editable,
    Date,
}

/// Where a column appears in the card a row becomes below 768px, as PHP `ListMobileRole`.
#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MobileRole {
    Title,
    Meta,
    Control,
    Hidden,
}

/// A filter of the search bar, as an entry of PHP `field_searchable`.
pub struct SearchField {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: FilterKind,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FilterKind {
    /// Rows whose value contains the text.
    Text,
    /// Rows whose value equals the number.
    Number,
    /// One of fixed options, whose labels are Label keys.
    Select(&'static [(&'static str, &'static str)]),
    /// One of the records the section offers through `AdminList::filter_options`.
    Relation,
}

/// PHP `actions`. `export` (#54), `copy` (#60) and `view` are drawn as configured but stay disabled until they exist.
pub struct Actions {
    pub edit: bool,
    pub create: bool,
    pub delete: bool,
    pub selectable: bool,
    pub export: bool,
    pub copy: bool,
    pub view: bool,
}

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Asc,
    Desc,
}

#[derive(Serialize)]
pub struct FilterOption {
    pub value: String,
    pub label: String,
}

/// A value the list saves on a row, from an editable column.
pub enum ListChange {
    IsActive(bool),
    Sort(i32),
}

/// What an Admin Section supplies to the one list of `handlers::admin::lists`: its configuration entry and the typed
/// queries and values behind its keys.
pub trait AdminList: AdminSection {
    const LIST: &'static ListSection;

    /// The section's filters, as the query string carries them.
    type Filters: QueryInput + DeserializeOwned + Serialize + Send;

    /// Every record the list may show, with what its cells read loaded.
    fn list_query() -> Builder<Self>;

    /// Narrows by the filter `key` of the configuration entry.
    fn filter(query: Builder<Self>, key: &str, filters: &Self::Filters) -> Builder<Self>;

    /// The ordering of the column `key`, `id` included; `None` for a key the section cannot order by.
    fn order(key: &str, direction: Direction) -> Option<Order>;

    /// The options of the relation filter `key`.
    fn filter_options(_key: &str) -> impl Future<Output = laravel::Result<Vec<FilterOption>>> + Send {
        async { Ok(Vec::new()) }
    }

    /// The value of the column `key` in the record's row.
    fn cell(&self, key: &str) -> laravel::Result<Value>;

    fn change(self, change: ListChange) -> impl Future<Output = laravel::Result<()>> + Send;

    /// The selected records still there, in the order they can be deleted.
    fn selected(ids: &[u64]) -> impl Future<Output = laravel::Result<Vec<Self>>> + Send;
}

impl ListSection {
    pub fn column(&self, key: &str) -> Option<&Column> {
        self.columns.iter().find(|column| column.key == key)
    }

    pub fn is_orderable(&self, key: &str) -> bool {
        self.column(key).is_some_and(|column| column.orderable)
    }

    pub fn is_editable(&self, key: &str) -> bool {
        self.column(key).is_some_and(|column| column.editable)
    }
}

impl Column {
    pub const fn new(key: &'static str, label: &'static str, kind: ColumnKind) -> Self {
        Self {
            key,
            label,
            kind,
            class: None,
            orderable: false,
            editable: matches!(kind, ColumnKind::Editable),
            mobile: MobileRole::default_for(key, kind),
        }
    }

    pub const fn orderable(self) -> Self {
        Self {
            orderable: true,
            ..self
        }
    }

    /// PHP `editable` on a boolean: a switch saving from the list.
    pub const fn editable(self) -> Self {
        Self { editable: true, ..self }
    }

    pub const fn class(self, class: &'static str) -> Self {
        Self {
            class: Some(class),
            ..self
        }
    }

    pub const fn mobile(self, mobile: MobileRole) -> Self {
        Self { mobile, ..self }
    }
}

impl MobileRole {
    /// PHP `ListMobileRole::forColumn` for a column without its own `mobile`.
    const fn default_for(key: &str, kind: ColumnKind) -> Self {
        match kind {
            ColumnKind::Boolean => Self::Control,
            _ if is(key, "title") || is(key, "name") => Self::Title,
            ColumnKind::Relation => Self::Meta,
            _ if is(key, "id") => Self::Meta,
            _ => Self::Hidden,
        }
    }
}

impl Direction {
    pub fn of<M, T: Decode>(self, column: ModelColumn<M, T>) -> Order {
        match self {
            Self::Asc => column.asc(),
            Self::Desc => column.desc(),
        }
    }
}

impl ListChange {
    pub fn column(&self) -> &'static str {
        match self {
            Self::IsActive(_) => "is_active",
            Self::Sort(_) => "sort",
        }
    }
}

/// A date cell, in the admin's timezone.
pub fn date(timestamp: &Timestamp) -> laravel::Result<Value> {
    Ok(Value::from(timestamp.in_tz(TIME_ZONE)?.format(DATE_FORMAT).to_string()))
}

const fn is(key: &str, name: &str) -> bool {
    let (key, name) = (key.as_bytes(), name.as_bytes());
    if key.len() != name.len() {
        return false;
    }
    let mut index = 0;
    while index < key.len() {
        if key[index] != name[index] {
            return false;
        }
        index += 1;
    }
    true
}

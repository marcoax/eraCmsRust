//! List columns: their kinds, ordering, inline writers and the values their cells show.

use std::collections::HashMap;
use std::pin::Pin;

use laravel::db::{self, AssertSqlSafe, Decode, Order};
use laravel::model::{Column as ModelColumn, Model};
use laravel::numeric::Decimal;
use laravel::time::{Dates, Timestamp, civil::Date};
use serde::Serialize;
use serde_json::{Value, json};

use super::actions::allows;
use super::{AdminList, ListPage, ListSection};
use crate::admin_fields::Field;
use crate::admin_form::{AdminSection, SORT_CLASS};
use crate::config::media as presets;
use crate::models::{AdminUser, IMAGES, Media};

const DATE_FORMAT: &str = "%d/%m/%Y";
/// The timezone of the eraCms PHP admin, whose dates the list shows.
const TIME_ZONE: &str = "Europe/Rome";

pub type CellSave = Pin<Box<dyn Future<Output = laravel::Result<()>> + Send>>;

/// A list column, as an entry of PHP `field`.
#[derive(Clone, Copy)]
pub struct Column {
    pub key: &'static str,
    /// The Label key of its header, translated by the page.
    pub label: &'static str,
    pub kind: ColumnKind,
    /// The record field an extension Column Kind shows, as PHP `field`.
    pub field: Option<&'static str>,
    pub class: Option<&'static str>,
    /// CSS classes for the input of an editable cell.
    pub control_class: Option<&'static str>,
    pub order_field: Option<fn(Direction) -> Order>,
    editable: bool,
    pub mobile: MobileRole,
    /// The roles that may see the column, as PHP `roles`; empty for all.
    pub roles: &'static [&'static str],
}

pub struct CellWriter<S, F: Field> {
    pub target: &'static str,
    pub field: F,
    /// Given the record, the value and the Admin User who saves.
    pub save: fn(S, F::Output, AdminUser) -> CellSave,
}

// Columns share a record type, but each writer keeps its own field's output type.
trait SaveCell<S>: Sync {
    fn save(&'static self, record: S, key: &'static str, value: Value, actor: AdminUser) -> CellSave;
}

impl<S: AdminSection, F: Field + Sync> SaveCell<S> for CellWriter<S, F> {
    fn save(&'static self, record: S, key: &'static str, value: Value, actor: AdminUser) -> CellSave {
        Box::pin(async move {
            let parsed = self.field.parse(key, value, record.id()).await?;
            (self.save)(record, parsed, actor).await
        })
    }
}

pub struct ColumnBinding<S: 'static> {
    column: Column,
    writer: Option<&'static dyn SaveCell<S>>,
}

impl<S> ColumnBinding<S> {
    pub const fn metadata(self) -> Column {
        Column {
            editable: self.writer.is_some(),
            ..self.column
        }
    }

    pub fn key(&self) -> &'static str {
        self.column.key
    }

    pub async fn save(&self, record: S, value: Value, actor: AdminUser) -> laravel::Result<()> {
        let Some(writer) = self.writer else {
            laravel::abort!(403);
        };
        writer.save(record, self.column.key, value, actor).await
    }
}

/// A Column Kind: how a column draws its cell, each drawn by its component in the cell registry of the `Admin/List`
/// page.
#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ColumnKind {
    Text,
    /// The title of a related record, `null` without one.
    Relation,
    Boolean,
    /// A text input saving the value from the list.
    Editable,
    /// A date in the admin's format.
    Date,
    /// The thumbnail of the record's image, linking to the file.
    Image,
    /// A swatch of the stored colour, with its value.
    Color,
    /// A read-only input with a copy button.
    Readonly,
    /// The section's own cell, the demo view of eraCms PHP.
    Custom,
}

impl ColumnKind {
    /// PHP draws these through a Blade view: here their cell carries the raw value with its field and model, and the
    /// page's registry draws it.
    pub fn is_extension(self) -> bool {
        matches!(self, Self::Readonly | Self::Custom)
    }
}

/// Where a column appears in the card a row becomes below 768px, as PHP `ListMobileRole`.
#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MobileRole {
    /// The thumbnail at the start of the card.
    Media,
    Title,
    Meta,
    Control,
    Hidden,
}

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Asc,
    Desc,
}

pub trait ListColumns: Sized + 'static {
    const BINDINGS: &'static [ColumnBinding<Self>];
    const COLUMNS: &'static [Column];
}

/// The most columns a list is ordered by, as PHP `AdminListOrder::MAX_SORTS`.
const MAX_SORTS: usize = 3;

impl ListSection {
    pub fn column(&self, key: &str) -> Option<&Column> {
        self.columns.iter().find(|column| column.key == key)
    }

    /// The columns the Admin User may see, as PHP `AdminSectionConfig::columns`.
    pub fn columns_for(&self, admin_user: &AdminUser) -> Vec<&Column> {
        self.columns
            .iter()
            .filter(|column| allows(column.roles, admin_user))
            .collect()
    }

    /// The order the Admin User asked for, keeping only the orderable columns its roles show and the first mention of
    /// each, up to `MAX_SORTS`; a direction other than `desc` is ascending.
    pub fn sorts_for(&self, order_by: &[String], order_type: &[String], admin_user: &AdminUser) -> Vec<ListSort> {
        let columns = self.columns_for(admin_user);
        let mut sorts: Vec<ListSort> = Vec::new();

        for (index, key) in order_by.iter().enumerate() {
            if sorts.len() == MAX_SORTS {
                break;
            }
            let Some(column) = columns.iter().find(|column| column.key == key.as_str()) else {
                continue;
            };
            let Some(order_field) = column.order_field else {
                continue;
            };
            if sorts.iter().any(|sort| sort.key == column.key) {
                continue;
            }
            let direction = match order_type.get(index).map(String::as_str) {
                Some("desc") => Direction::Desc,
                _ => Direction::Asc,
            };
            sorts.push(ListSort {
                key: column.key,
                order_field,
                direction,
            });
        }

        sorts
    }

    /// Whether the Admin User may save the column `key` from the list.
    pub fn is_editable(&self, key: &str, admin_user: &AdminUser) -> bool {
        self.can_edit(admin_user)
            && self
                .column(key)
                .is_some_and(|column| column.editable && allows(column.roles, admin_user))
    }
}

/// A column the list is ordered by, as the query string asks.
pub struct ListSort {
    pub key: &'static str,
    pub order_field: fn(Direction) -> Order,
    pub direction: Direction,
}

impl Column {
    pub const fn new(key: &'static str, label: &'static str, kind: ColumnKind) -> Self {
        Self {
            key,
            label,
            kind,
            field: None,
            class: None,
            control_class: None,
            order_field: None,
            editable: false,
            mobile: MobileRole::default_for(key, kind),
            roles: &[],
        }
    }

    pub const fn orderable(self, order_field: fn(Direction) -> Order) -> Self {
        Self {
            order_field: Some(order_field),
            ..self
        }
    }

    pub const fn read_only<S>(self) -> ColumnBinding<S> {
        ColumnBinding {
            column: self,
            writer: None,
        }
    }

    pub const fn writable<S: AdminSection, F: Field + Sync>(
        self,
        writer: &'static CellWriter<S, F>,
    ) -> ColumnBinding<S> {
        assert!(is(self.key, writer.target), "The writer targets a different column");
        ColumnBinding {
            column: self,
            writer: Some(writer),
        }
    }

    /// The record field an extension Column Kind shows.
    pub const fn field(self, field: &'static str) -> Self {
        Self {
            field: Some(field),
            ..self
        }
    }

    pub const fn mobile(self, mobile: MobileRole) -> Self {
        Self { mobile, ..self }
    }

    pub const fn class(self, class: &'static str) -> Self {
        Self {
            class: Some(class),
            ..self
        }
    }

    pub const fn control_class(self, control_class: &'static str) -> Self {
        Self {
            control_class: Some(control_class),
            ..self
        }
    }

    pub const fn roles(self, roles: &'static [&'static str]) -> Self {
        Self { roles, ..self }
    }
}

/// The editable `sort` column of a list: a section adds its ordering and writer.
pub const SORT: Column = Column::new("sort", "column.sort", ColumnKind::Editable)
    .class(SORT_CLASS)
    .control_class(SORT_CLASS);

impl MobileRole {
    /// PHP `ListMobileRole::forColumn` for a column without its own `mobile`.
    const fn default_for(key: &str, kind: ColumnKind) -> Self {
        match kind {
            ColumnKind::Image => Self::Media,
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

    /// Orders a nullable integer column as MySQL does, NULL below every number: first ascending, last descending.
    /// PostgreSQL does the opposite. The sentinel lies below `i32`, so no stored number ties with NULL.
    pub fn nulls_lowest_int<M: Model>(self, column: ModelColumn<M, Option<i32>>) -> Order {
        self.of_sql(format!(
            "coalesce(cast({} as bigint), {})",
            qualified::<M, _>(column),
            i64::from(i32::MIN) - 1
        ))
    }

    /// As [`nulls_lowest_int`](Self::nulls_lowest_int) for a nullable text column. The prefix keeps a stored empty
    /// string above NULL.
    pub fn nulls_lowest_text<M: Model>(self, column: ModelColumn<M, Option<String>>) -> Order {
        self.of_sql(format!("coalesce('1' || {}, '')", qualified::<M, _>(column)))
    }

    /// As [`nulls_lowest_int`](Self::nulls_lowest_int) for a nullable date column. `-infinity` is below every date on
    /// PostgreSQL, and as text below every digit on SQLite.
    pub fn nulls_lowest_date<M: Model>(self, column: ModelColumn<M, Option<Date>>) -> Order {
        self.of_sql(format!("coalesce({}, '-infinity')", qualified::<M, _>(column)))
    }

    /// As [`nulls_lowest_int`](Self::nulls_lowest_int) for a nullable decimal column. The sentinel has 101 digits, more
    /// than a column of this app declares.
    pub fn nulls_lowest_decimal<M: Model>(self, column: ModelColumn<M, Option<Decimal>>) -> Order {
        self.of_sql(format!("coalesce({}, -1e100)", qualified::<M, _>(column)))
    }

    fn of_sql(self, sql: String) -> Order {
        let expr = db::raw!(AssertSqlSafe(sql));
        match self {
            Self::Asc => expr.asc(),
            Self::Desc => expr.desc(),
        }
    }
}

/// The column's quoted name with its table; both come from the model, never from a request.
fn qualified<M: Model, T>(column: ModelColumn<M, T>) -> String {
    format!("\"{}\".\"{}\"", M::META.table, column.name())
}

/// A date cell, in the admin's timezone.
pub fn date(timestamp: &Timestamp) -> laravel::Result<Value> {
    Ok(Value::from(timestamp.in_tz(TIME_ZONE)?.format(DATE_FORMAT).to_string()))
}

/// The current date in the admin's timezone.
pub fn today() -> laravel::Result<Date> {
    Ok(laravel::now().in_tz(TIME_ZONE)?.date())
}

/// A date cell of a calendar date, empty without one.
pub fn calendar_date(date: Option<Date>) -> Value {
    date.map_or(Value::Null, |date| Value::from(date.strftime(DATE_FORMAT).to_string()))
}

/// The image cells of a page, from the `AdminList::THUMBNAIL` of its records: the `admin` thumbnail the form shows and
/// the file it links to, keyed by media id.
#[derive(Default)]
pub struct Thumbnails(HashMap<u64, Value>);

impl<S: AdminList> ListPage<S> for Thumbnails {
    /// Reads the images in one query, whatever the number of rows; an image whose thumbnail cannot be made has none.
    async fn load(records: &[S]) -> laravel::Result<Self> {
        let ids: Vec<u64> = records.iter().filter_map(|record| *S::THUMBNAIL.get(record)).collect();
        if ids.is_empty() {
            return Ok(Self::default());
        }
        let images = Media::query()
            .filter(Media::id.is_in(&ids) & Media::collection_name.eq(IMAGES))
            .get()
            .await?;

        let mut thumbnails = HashMap::new();
        for image in images {
            if let Some(thumbnail) = image.variant_url(presets::ADMIN).await {
                thumbnails.insert(image.id, json!({ "thumbnail": thumbnail, "url": image.url().await? }));
            }
        }

        Ok(Self(thumbnails))
    }
}

impl Thumbnails {
    /// The image cell of `record`, empty without an image.
    pub fn cell<S: AdminList>(&self, record: &S) -> Value {
        S::THUMBNAIL
            .get(record)
            .and_then(|id| self.0.get(&id))
            .cloned()
            .unwrap_or(Value::Null)
    }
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

/// Declares a model's list columns once: the registry reads their metadata, the PATCH handler their typed writers.
/// A migrated section declares them in its own `list.rs`; the others still do in `config::admin_list`.
macro_rules! list_columns {
    ($model:ty, $($binding:expr),+ $(,)?) => {
        impl $crate::admin_list::ListColumns for $model {
            const BINDINGS: &'static [$crate::admin_list::ColumnBinding<Self>] = &[$($binding),+];
            const COLUMNS: &'static [$crate::admin_list::Column] =
                &[$($crate::admin_list::ColumnBinding::<Self>::metadata($binding)),+];
        }
    };
}

/// A writer that validates with `$field` and updates the single typed `$column` of the bound record.
macro_rules! cell_writer {
    ($model:ty, $column:ident, $field:expr) => {
        $crate::admin_list::CellWriter {
            target: stringify!($column),
            field: $field,
            save: |mut record: $model, value, _| {
                Box::pin(async move {
                    ::laravel::model::update!(record { $column: value }).await?;
                    Ok(())
                })
            },
        }
    };
}

/// The `id` column of a list: a section closes it with its inline access.
macro_rules! id_column {
    ($model:ty) => {
        $crate::admin_list::Column::new("id", "column.id", $crate::admin_list::ColumnKind::Text)
            .orderable(|direction| direction.of(<$model>::id))
    };
}

/// The `is_active` column of a list, as [`id_column!`].
macro_rules! is_active_column {
    ($model:ty) => {
        $crate::admin_list::Column::new("is_active", "column.isActive", $crate::admin_list::ColumnKind::Boolean)
            .orderable(|direction| direction.of(<$model>::is_active))
    };
}

/// The `created_at` column of a list, as [`id_column!`].
macro_rules! created_at_column {
    ($model:ty) => {
        $crate::admin_list::Column::new("created_at", "column.createdAt", $crate::admin_list::ColumnKind::Date)
            .orderable(|direction| direction.of(<$model>::created_at))
    };
}

/// The `updated_at` column of a list, as [`id_column!`].
macro_rules! updated_at_column {
    ($model:ty) => {
        $crate::admin_list::Column::new("updated_at", "column.updatedAt", $crate::admin_list::ColumnKind::Date)
            .orderable(|direction| direction.of(<$model>::updated_at))
    };
}

pub(crate) use {cell_writer, created_at_column, id_column, is_active_column, list_columns, updated_at_column};

#[cfg(test)]
mod tests {
    use super::ColumnKind;

    #[test]
    fn every_editable_column_has_a_typed_writer_and_a_unique_key() {
        for section in crate::config::admin_list::SECTIONS {
            let mut keys = std::collections::HashSet::new();
            for column in section.columns {
                assert!(
                    keys.insert(column.key),
                    "Duplicate {}.{}",
                    section.routes.key,
                    column.key
                );
                if column.kind == ColumnKind::Editable {
                    assert!(
                        column.editable,
                        "Missing writer for {}.{}",
                        section.routes.key, column.key
                    );
                }
            }
        }
    }
}

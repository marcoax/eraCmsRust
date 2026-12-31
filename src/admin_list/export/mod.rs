//! The downloaded list: one table of data, whatever the format, and the formats that write it. A model declares its
//! columns in `AdminList::EXPORT_COLUMNS`. A new format is a module with its [`ExportFormat`], its entry in
//! [`EXPORT_FORMATS`] and its label.

mod csv;
mod xlsx;

use laravel::time::{Timestamp, civil::Date};

use super::AdminList;
use super::columns::TIME_ZONE;

/// The formats a list can be downloaded in, in the order of the menu.
pub const EXPORT_FORMATS: &[&dyn ExportFormat] = &[&csv::Csv, &xlsx::Xlsx];

pub fn export_format(key: &str) -> Option<&'static dyn ExportFormat> {
    EXPORT_FORMATS.iter().copied().find(|format| format.key() == key)
}

/// A file format of the export. What only one format needs stays in its implementation.
pub trait ExportFormat: Sync {
    /// Its name in the route, which is also the extension of the file.
    fn key(&self) -> &'static str;

    /// The Label key of its menu entry.
    fn label(&self) -> &'static str;

    fn content_type(&self) -> &'static str;

    /// The contents of the file.
    fn write(&self, table: &ExportTable) -> laravel::Result<Vec<u8>>;
}

/// The exported data, which knows nothing of the file formats.
pub struct ExportTable {
    pub headings: Vec<&'static str>,
    pub rows: Vec<Vec<ExportCell>>,
}

/// A missing value is an empty text.
pub enum ExportCell {
    Integer(u64),
    Text(String),
}

impl ExportTable {
    pub fn of<S: AdminList>(records: &[S]) -> laravel::Result<Self> {
        let rows = records
            .iter()
            .map(|record| S::EXPORT_COLUMNS.iter().map(|column| column.cell(record)).collect())
            .collect::<laravel::Result<_>>()?;

        Ok(Self {
            headings: S::EXPORT_COLUMNS.iter().map(|column| column.heading).collect(),
            rows,
        })
    }
}

/// An exported column: its heading, written untranslated, and its typed value.
pub struct ExportColumn<S> {
    heading: &'static str,
    value: ExportValue<S>,
}

enum ExportValue<S> {
    Integer(fn(&S) -> u64),
    Text(fn(&S) -> Option<String>),
    Date(&'static str, fn(&S) -> Option<Date>),
    Timestamp(&'static str, fn(&S) -> Timestamp),
}

impl<S> ExportColumn<S> {
    pub const fn integer(heading: &'static str, value: fn(&S) -> u64) -> Self {
        Self {
            heading,
            value: ExportValue::Integer(value),
        }
    }

    pub const fn text(heading: &'static str, value: fn(&S) -> Option<String>) -> Self {
        Self {
            heading,
            value: ExportValue::Text(value),
        }
    }

    /// A calendar date, written with the `strftime` directives of `format`: it has no time to show.
    pub const fn date(heading: &'static str, format: &'static str, value: fn(&S) -> Option<Date>) -> Self {
        Self {
            heading,
            value: ExportValue::Date(format, value),
        }
    }

    /// A moment in the admin's timezone, written with the `strftime` directives of `format`.
    pub const fn timestamp(heading: &'static str, format: &'static str, value: fn(&S) -> Timestamp) -> Self {
        Self {
            heading,
            value: ExportValue::Timestamp(format, value),
        }
    }

    fn cell(&self, record: &S) -> laravel::Result<ExportCell> {
        Ok(match self.value {
            ExportValue::Integer(value) => ExportCell::Integer(value(record)),
            ExportValue::Text(value) => ExportCell::Text(value(record).unwrap_or_default()),
            ExportValue::Date(format, value) => ExportCell::Text(
                value(record)
                    .map(|date| date.strftime(format).to_string())
                    .unwrap_or_default(),
            ),
            ExportValue::Timestamp(format, value) => {
                ExportCell::Text(value(record).in_tz(TIME_ZONE)?.strftime(format).to_string())
            }
        })
    }
}

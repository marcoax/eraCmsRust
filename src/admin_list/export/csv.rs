use std::borrow::Cow;

use csv::{QuoteStyle, WriterBuilder};

use super::{ExportCell, ExportFormat, ExportTable};

/// Tells Excel that the file is UTF-8.
const BYTE_ORDER_MARK: &str = "\u{feff}";
const FORMULA_PREFIXES: [char; 4] = ['=', '+', '-', '@'];

/// Comma separated, with every value quoted.
pub(super) struct Csv;

impl ExportFormat for Csv {
    fn key(&self) -> &'static str {
        "csv"
    }

    fn label(&self) -> &'static str {
        "list.exportCsv"
    }

    fn content_type(&self) -> &'static str {
        "text/csv"
    }

    fn write(&self, table: &ExportTable) -> laravel::Result<Vec<u8>> {
        let mut writer = WriterBuilder::new()
            .quote_style(QuoteStyle::Always)
            .from_writer(BYTE_ORDER_MARK.as_bytes().to_vec());

        writer.write_record(&table.headings)?;
        for row in &table.rows {
            for cell in row {
                match cell {
                    ExportCell::Integer(number) => writer.write_field(number.to_string())?,
                    ExportCell::Text(text) => writer.write_field(without_formula(text).as_bytes())?,
                }
            }
            writer.write_record(None::<&[u8]>)?;
        }

        Ok(writer.into_inner().map_err(|error| error.into_error())?)
    }
}

/// A spreadsheet runs a value that starts like a formula: a leading apostrophe makes it a text.
fn without_formula(text: &str) -> Cow<'_, str> {
    if text.starts_with(FORMULA_PREFIXES) {
        Cow::Owned(format!("'{text}"))
    } else {
        Cow::Borrowed(text)
    }
}

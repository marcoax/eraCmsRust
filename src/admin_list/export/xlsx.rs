use rust_xlsxwriter::{ColNum, RowNum, Workbook};

use super::{ExportCell, ExportFormat, ExportTable};

/// The most a cell can hold, in UTF-16 code units: beyond it the crate refuses the text.
const CELL_LIMIT: usize = 32_767;

pub(super) struct Xlsx;

impl ExportFormat for Xlsx {
    fn key(&self) -> &'static str {
        "xlsx"
    }

    fn label(&self) -> &'static str {
        "list.exportXlsx"
    }

    fn content_type(&self) -> &'static str {
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    }

    fn write(&self, table: &ExportTable) -> laravel::Result<Vec<u8>> {
        let mut workbook = Workbook::new();
        let sheet = workbook.add_worksheet();

        for (column, heading) in table.headings.iter().enumerate() {
            sheet.write_string(0, ColNum::try_from(column)?, *heading)?;
        }
        for (index, row) in table.rows.iter().enumerate() {
            let line = RowNum::try_from(index + 1)?;
            for (column, cell) in row.iter().enumerate() {
                let column = ColNum::try_from(column)?;
                match cell {
                    ExportCell::Integer(number) => sheet.write_number(line, column, *number as f64)?,
                    // Always a string cell, so a text like `=1+1` never becomes a formula.
                    ExportCell::Text(text) => sheet.write_string(line, column, within_cell_limit(text))?,
                };
            }
        }

        Ok(workbook.save_to_buffer()?)
    }
}

/// The longest start of `text` a cell can hold, never cutting a character in two.
fn within_cell_limit(text: &str) -> &str {
    let mut units = 0;
    let end = text.char_indices().find_map(|(start, character)| {
        units += character.len_utf16();
        (units > CELL_LIMIT).then_some(start)
    });

    &text[..end.unwrap_or(text.len())]
}

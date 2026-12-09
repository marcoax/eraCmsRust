//! The fields an Admin Section's form shows, declared next to its model and drawn by the generic `Admin/Edit` page.
//!
//! In the spirit of eraCms PHP `getFieldSpec` and `DataTypeFactory`: a field declares how it is shown, never how it is
//! validated (the typed input of the model does that).

use serde::Serialize;

/// The width of a row item without its own, as `DataTypeFactory::addStartItem` gives it.
const ROW_ITEM_WIDTH: &str = "col-span-12 md:col-span-4";
const ROW_ITEM_MODAL_WIDTH: &str = "col-span-12 md:col-span-6";
/// eraCms PHP `config/eraCms/admin/option.php` `sort.form-class`.
const SORT_WIDTH: &str = "col-span-4 sm:col-span-2 lg:col-span-1";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormField {
    pub key: &'static str,
    #[serde(flatten)]
    pub kind: FieldKind,
    /// The Label key of its caption, translated by the page.
    pub label: &'static str,
    /// Draws the asterisk only: the model's input decides what is required.
    pub required: bool,
    /// Holds text in each Website Locale.
    pub per_locale: bool,
    /// The grid width of the control on the page (`cssClassElement`); `None` takes the whole row after the label.
    pub width: Option<&'static str>,
    /// The grid width of the control in a modal form (`cssClassElementModal`).
    pub modal_width: Option<&'static str>,
    /// Whether the field opens or closes a row shared with its neighbours; `None` is a row of its own.
    pub row_item: Option<RowItem>,
    /// Shown only for a record already saved, as `saved_record_only` in PHP.
    #[serde(skip)]
    pub saved_record_only: bool,
}

/// A kind of field an admin form can show: each has one React component in `resources/js/components/admin/form`.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FieldKind {
    ReadOnly,
    Input,
    ClearableInput,
    Colour,
    Link,
    Sort,
    Checkbox,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RowItem {
    Start,
    Stop,
}

impl FormField {
    pub fn new(key: &'static str, label: &'static str, kind: FieldKind) -> Self {
        let width = match kind {
            FieldKind::Sort => Some(SORT_WIDTH),
            _ => None,
        };

        Self {
            key,
            kind,
            label,
            required: false,
            per_locale: false,
            width,
            modal_width: width,
            row_item: None,
            saved_record_only: false,
        }
    }

    pub fn required(self) -> Self {
        Self { required: true, ..self }
    }

    pub fn per_locale(self) -> Self {
        Self {
            per_locale: true,
            ..self
        }
    }

    pub fn saved_record_only(self) -> Self {
        Self {
            saved_record_only: true,
            ..self
        }
    }

    pub fn width(self, width: &'static str) -> Self {
        Self {
            width: Some(width),
            ..self
        }
    }

    pub fn start_row(self) -> Self {
        self.row(RowItem::Start)
    }

    pub fn stop_row(self) -> Self {
        self.row(RowItem::Stop)
    }

    fn row(self, row_item: RowItem) -> Self {
        Self {
            width: self.width.or(Some(ROW_ITEM_WIDTH)),
            modal_width: self.modal_width.or(Some(ROW_ITEM_MODAL_WIDTH)),
            row_item: Some(row_item),
            ..self
        }
    }
}

/// The fields a form shows for a new record, or for a saved one.
pub fn shown(fields: Vec<FormField>, is_saved: bool) -> Vec<FormField> {
    fields
        .into_iter()
        .filter(|field| is_saved || !field.saved_record_only)
        .collect()
}

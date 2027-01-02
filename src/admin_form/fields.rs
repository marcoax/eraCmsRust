use std::borrow::Cow;
use std::collections::BTreeMap;

use serde::Serialize;

use super::media::{ImageCrop, MediaUpload};
use super::parent_tree::TreeOption;
use crate::admin_fields::{DecimalField, IntegerField, TextRules};
use crate::models::Setting;

/// The width of the `sort` field in the forms.
const SORT_WIDTH: &str = "col-span-4 sm:col-span-2 lg:col-span-1";
/// The width of a number control.
const NUMBER_WIDTH: &str = "col-span-12 md:col-span-2";

/// The width the page gives a control that declares none (`CONTROL_CLASS` in `AdminForm.tsx`).
pub const WHOLE_ROW: &str = "col-span-12 sm:col-span-9 lg:col-span-10";
/// The 80px input of the `sort` field, the same in the forms and in the lists. In pixels, because the admin's root font
/// size makes `w-20` 70px; the minimum width keeps a narrow table cell from shrinking it.
pub const SORT_CLASS: &str = "w-[80px] min-w-[80px]";

/// A warning above an Admin Section's form, translated by the page with its Label key and parameters.
#[derive(Debug, Clone, Serialize)]
pub struct FormWarning {
    pub key: &'static str,
    pub params: BTreeMap<String, String>,
}

impl FormWarning {
    pub fn new(key: &'static str) -> Self {
        Self {
            key,
            params: BTreeMap::new(),
        }
    }

    pub fn with(mut self, name: &str, value: impl Into<String>) -> Self {
        self.params.insert(name.to_owned(), value.into());
        self
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormField {
    pub key: &'static str,
    #[serde(flatten)]
    pub kind: FieldKind,
    /// The Label key of its caption, translated by the page.
    pub label: Cow<'static, str>,
    /// Draws the asterisk only: the model's input decides what is required.
    pub required: bool,
    /// Holds text in each Website Locale.
    pub per_locale: bool,
    /// Draws the asterisk in the Secondary Locale too, where a text may otherwise be left empty.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub required_in_secondary: bool,
    /// The grid width of the control on the page (`cssClassElement`); `None` takes the whole row after the label.
    pub width: Option<&'static str>,
    /// The grid width of the control in a modal form (`cssClassElementModal`).
    pub modal_width: Option<&'static str>,
    /// CSS classes added to the control itself, inside its grid width.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class: Option<&'static str>,
    /// Stable across removal of unreadable cells.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span: Option<u8>,
    /// The tab of the form page holding the field.
    pub tab: FormTab,
    /// The Label key of the tip behind the info icon above the label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tip: Option<&'static str>,
    /// The Label key of the hint in parentheses under the label; it replaces the one the Field Kind draws.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_msg: Option<&'static str>,
    /// Shown only for a record already saved.
    #[serde(skip)]
    pub saved_record_only: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FormTab {
    Content,
    Seo,
}

/// A kind of field an admin form can show: each has one React component in `resources/js/components/admin/form`.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FieldKind {
    ReadOnly,
    Input,
    Email,
    /// A password that can be shown while typing. With `min_length` it explains the Password Policy.
    #[serde(rename_all = "camelCase")]
    Password {
        min_length: Option<usize>,
    },
    MultipleSelect {
        options: Vec<RelationOption>,
    },
    TextSelect {
        options: Vec<RelationOption<String>>,
    },
    /// Text with a button that copies it to the clipboard.
    CopyableInput,
    Textarea,
    ClearableInput,
    CodeGenerator,
    /// A password the button draws: never shown back once saved.
    PasswordGenerator,
    Colour,
    Link,
    Integer {
        min: Option<i32>,
        max: Option<i32>,
    },
    /// A number with decimal places.
    Decimal {
        min: Option<i32>,
        step: String,
    },
    Checkbox,
    Select {
        options: Vec<RelationOption>,
    },
    SearchableSelect {
        options: Vec<RelationOption>,
    },
    RelationCheckboxes {
        options: Vec<RelationOption>,
    },
    /// Text with a live length counter against a recommended length, past which it warns without refusing, on one line
    /// or on `lines` rows.
    #[serde(rename_all = "camelCase")]
    CountedText {
        recommended_length: u16,
        lines: Option<u8>,
        /// The Label key of the hint beside the counter.
        hint: &'static str,
    },
    /// A date typed or picked as `DD-MM-YYYY`.
    Date,
    /// Two dates in one row, the field's key the start and `end` the end, each with its own label and error.
    #[serde(rename_all = "camelCase")]
    DateRange {
        end: &'static str,
        /// The Label key of the end date.
        end_label: &'static str,
    },
    /// A position picked on a Google map by address search or by dragging its marker, the field's key the latitude and
    /// `lng` the longitude, cleared together.
    #[serde(rename_all = "camelCase")]
    Coordinates {
        lng: &'static str,
        /// Set by [`load_maps_key`]. The picker also tries to load the map without a browser key and warns the user.
        maps_key: Option<String>,
    },
    /// Hours and minutes typed or picked as `HH:mm` on the 24-hour clock.
    Time,
    /// A switch on a row of its own, its label beside it.
    Switch,
    /// HTML written in a rich text editor with the toolbar of `RichTextEditor.tsx`; the model sanitizes what it saves.
    RichText,
    /// A select of every record of the section placed in its tree.
    ParentTree {
        options: Vec<TreeOption>,
    },
    /// One document sent as soon as it is chosen to `upload_url`, whose answer is the media id the form saves.
    DocumentUpload(MediaUpload),
    /// One image, uploaded as a document is, with a preview in the dropzone and a phone camera button.
    ImageUpload(MediaUpload),
    /// One image cropped in the browser and sent with the save as a data URI under `cropped`; the field's key keeps the
    /// media id of the crop already stored, which the new crop replaces.
    ImageCrop(ImageCrop),
}

#[derive(Debug, Clone, Serialize)]
pub struct RelationOption<T = u64> {
    pub value: T,
    pub label: String,
}

impl FormField {
    pub fn new(key: &'static str, label: impl Into<Cow<'static, str>>, kind: FieldKind) -> Self {
        let width = match kind {
            FieldKind::Integer { .. } => Some(SORT_WIDTH),
            FieldKind::Decimal { .. } => Some(NUMBER_WIDTH),
            _ => None,
        };

        Self {
            key,
            kind,
            label: label.into(),
            required: false,
            per_locale: false,
            required_in_secondary: false,
            width,
            modal_width: width,
            class: None,
            row: None,
            span: None,
            tab: FormTab::Content,
            tip: None,
            extra_msg: None,
            saved_record_only: false,
        }
    }

    pub fn text<T: TextRules>(key: &'static str, label: impl Into<Cow<'static, str>>, kind: FieldKind, _: &T) -> Self {
        Self {
            required: T::REQUIRED,
            ..Self::new(key, label, kind)
        }
    }

    pub fn integer(key: &'static str, label: impl Into<Cow<'static, str>>, field: &IntegerField) -> Self {
        let kind = FieldKind::Integer {
            min: field.min,
            max: field.max,
        };
        Self {
            required: field.required,
            ..Self::new(key, label, kind)
        }
    }

    pub fn decimal(key: &'static str, label: impl Into<Cow<'static, str>>, field: &DecimalField) -> Self {
        let kind = FieldKind::Decimal {
            min: field.min,
            step: field.step(),
        };
        Self {
            required: field.required,
            ..Self::new(key, label, kind)
        }
    }

    /// The keys of its values: a control of two values has two.
    pub(super) fn keys(&self) -> impl Iterator<Item = &'static str> {
        let second = match self.kind {
            FieldKind::DateRange { end, .. } => Some(end),
            FieldKind::Coordinates { lng, .. } => Some(lng),
            _ => None,
        };
        std::iter::once(self.key).chain(second)
    }

    pub fn required(self) -> Self {
        Self { required: true, ..self }
    }

    pub fn in_seo_tab(self) -> Self {
        Self {
            tab: FormTab::Seo,
            ..self
        }
    }

    pub fn saved_record_only(self) -> Self {
        Self {
            saved_record_only: true,
            ..self
        }
    }

    pub fn tip(self, tip: &'static str) -> Self {
        Self { tip: Some(tip), ..self }
    }

    pub fn width(self, width: &'static str) -> Self {
        Self {
            width: Some(width),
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

/// The Coordinates field whose longitude is posted as `lng`, its map still without a browser key.
pub fn coordinates(lng: &'static str) -> FieldKind {
    FieldKind::Coordinates { lng, maps_key: None }
}

/// Gives the map of every Coordinates field the browser key of the Settings.
pub async fn load_maps_key(fields: &mut [FormField]) -> laravel::Result<()> {
    for field in fields {
        if let FieldKind::Coordinates { maps_key, .. } = &mut field.kind {
            *maps_key = Setting::google_maps_key().await?;
        }
    }
    Ok(())
}

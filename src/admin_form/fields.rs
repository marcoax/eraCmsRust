use std::borrow::Cow;

use serde::Serialize;

use super::media::{ImageCrop, MediaUpload};
use super::parent_tree::TreeOption;
use crate::admin_fields::{DecimalField, IntegerField, TextRules};
use crate::config::services::GoogleMaps;

/// The width of a row item without its own, as `DataTypeFactory::addStartItem` gives it.
const ROW_ITEM_WIDTH: &str = "col-span-12 md:col-span-4";
const ROW_ITEM_MODAL_WIDTH: &str = "col-span-12 md:col-span-6";
/// eraCms PHP `config/eraCms/admin/option.php` `sort.form-class`.
const SORT_WIDTH: &str = "col-span-4 sm:col-span-2 lg:col-span-1";
/// The width eraCms PHP `NumberObject` gives its control.
const NUMBER_WIDTH: &str = "col-span-12 md:col-span-2";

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
    /// Whether the field opens, continues or closes a row shared with its neighbours; `None` is a row of its own.
    pub row_item: Option<RowItem>,
    /// The tab of the form page holding the field, as `section` in the PHP field spec.
    pub tab: FormTab,
    /// The Label key of the tip behind the info icon above the label, as `hint` in the PHP field spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tip: Option<&'static str>,
    /// The Label key of the hint in parentheses under the label, as `extraMsg` in the PHP field spec; it replaces the
    /// one the Field Kind draws.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_msg: Option<&'static str>,
    /// Shown only for a record already saved, as `saved_record_only` in PHP.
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
    /// A password that can be shown while typing, as eraCms PHP `BasePassword`. With `min_length` it explains the
    /// Password Policy.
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
    /// Text with a button that copies it to the clipboard, as eraCms PHP `copyable-input-component`.
    CopyableInput,
    Textarea,
    ClearableInput,
    CodeGenerator,
    /// A password the button draws, as eraCms PHP `PasswordGeneratorObjectObject`: never shown back once saved.
    PasswordGenerator,
    Colour,
    Link,
    Integer {
        min: Option<i32>,
        max: Option<i32>,
    },
    /// A number with decimal places, as eraCms PHP `NumberObject`.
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
    /// Text with a live length counter against a recommended length, past which it warns without refusing, as eraCms
    /// PHP `SeoInputComponent` (one line) and `SeoTextComponent` (`lines` rows).
    #[serde(rename_all = "camelCase")]
    CountedText {
        recommended_length: u16,
        lines: Option<u8>,
        /// The Label key of the hint beside the counter.
        hint: &'static str,
    },
    /// A date typed or picked as `DD-MM-YYYY`, as eraCms PHP `DatePickerObject`.
    Date,
    /// Two dates in one row, the field's key the start and `end` the end, each with its own label and error, as eraCms
    /// PHP `DateRangeObject` with `admin/inputs/date_range.blade.php`.
    #[serde(rename_all = "camelCase")]
    DateRange {
        end: &'static str,
        /// The Label key of the end date.
        end_label: &'static str,
    },
    /// A position picked on a Google map by address search or by dragging its marker, the field's key the latitude and
    /// `lng` the longitude, cleared together, as eraCms PHP `GeoMap` with `AdminMapField.vue`.
    #[serde(rename_all = "camelCase")]
    Coordinates {
        lng: &'static str,
        /// The picker also tries to load the map without a browser key and warns the user.
        maps_key: Option<String>,
    },
    /// Hours and minutes typed or picked as `HH:mm` on the 24-hour clock, as eraCms PHP `TimePickerObject`.
    Time,
    /// A switch on a row of its own, its label beside it, as eraCms PHP `admin/inputs/switch.blade.php`.
    Switch,
    /// HTML written in a rich text editor with the toolbar of eraCms PHP; the model sanitizes what it saves.
    RichText,
    /// A select of every record of the section placed in its tree, as eraCms PHP `RelationTreeComponent`.
    ParentTree {
        options: Vec<TreeOption>,
    },
    /// One document sent as soon as it is chosen to `upload_url`, whose answer is the media id the form saves, as
    /// eraCms PHP `MediaDocUploadObject` with `container_media.blade.php`.
    DocumentUpload(MediaUpload),
    /// One image, uploaded as a document is, with a preview in the dropzone and a phone camera button, as eraCms PHP
    /// `MediaUploadObject`.
    ImageUpload(MediaUpload),
    /// One image cropped in the browser and sent with the save as a data URI under `cropped`, as eraCms PHP
    /// `ImageCropperObject` with `DataCropper`; the field's key keeps the media id of the crop already stored, which
    /// the new crop replaces.
    ImageCrop(ImageCrop),
}

#[derive(Debug, Clone, Serialize)]
pub struct RelationOption<T = u64> {
    pub value: T,
    pub label: String,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RowItem {
    Start,
    /// A field between the opening and the closing one, PHP's `column` row item.
    Column,
    Stop,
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
            row_item: None,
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

    pub fn required(self) -> Self {
        Self { required: true, ..self }
    }

    pub fn required_in_each_locale(self) -> Self {
        Self {
            required: true,
            per_locale: true,
            required_in_secondary: true,
            ..self
        }
    }

    pub fn per_locale(self) -> Self {
        Self {
            per_locale: true,
            ..self
        }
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

    pub fn extra_msg(self, extra_msg: &'static str) -> Self {
        Self {
            extra_msg: Some(extra_msg),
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

    /// `DataTypeFactory::addRowItem`, which gives no modal width of its own.
    pub fn in_row(self) -> Self {
        Self {
            width: self.width.or(Some(ROW_ITEM_WIDTH)),
            row_item: Some(RowItem::Column),
            ..self
        }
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

/// The Coordinates field whose longitude is posted as `lng`, its map loaded with the configured browser key.
pub fn coordinates(lng: &'static str) -> FieldKind {
    FieldKind::Coordinates {
        lng,
        maps_key: laravel::config().section::<GoogleMaps>().browser_key.clone(),
    }
}

/// The lengths search engines show in full, from eraCms PHP `seotools.lara_setting`.
const SEO_TITLE_LENGTH: u16 = 65;
const SEO_DESCRIPTION_LENGTH: u16 = 160;
const SEO_DESCRIPTION_LINES: u8 = 8;

pub fn seo_fields() -> Vec<FormField> {
    vec![
        FormField::new(
            "seo_title",
            "seo.title",
            FieldKind::CountedText {
                recommended_length: SEO_TITLE_LENGTH,
                lines: None,
                hint: "seo.titleHint",
            },
        )
        .per_locale()
        .in_seo_tab(),
        FormField::new(
            "seo_description",
            "seo.description",
            FieldKind::CountedText {
                recommended_length: SEO_DESCRIPTION_LENGTH,
                lines: Some(SEO_DESCRIPTION_LINES),
                hint: "seo.descriptionHint",
            },
        )
        .per_locale()
        .in_seo_tab(),
        FormField::new("seo_no_index", "seo.noIndex", FieldKind::Switch)
            .per_locale()
            .in_seo_tab(),
    ]
}

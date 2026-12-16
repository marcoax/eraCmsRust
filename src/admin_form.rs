//! The fields an Admin Section's form shows, declared next to its model and drawn by the generic `Admin/Edit` page.
//!
//! In the spirit of eraCms PHP `getFieldSpec` and `DataTypeFactory`: a field declares how it is shown, never how it is
//! validated (the typed input of the model does that).

use std::collections::HashMap;

use laravel::model::Model;
use laravel::prelude::route;
use laravel::routing::RouteModel;
use laravel::validation::ValidatesRequest;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::admin_fields::{IntegerField, TextRules};
use crate::config::media as presets;
use crate::config::services::GoogleMaps;
use crate::http::handlers::admin::media;
use crate::models::{AdminUser, Media, UploadField};

/// What every Admin Section supplies, with or without a form: its name, its list, the title of a record and how a
/// record is deleted, with its own domain rules.
pub trait AdminSection: Model + RouteModel {
    /// Names its upload routes and its media folder, and its Label `section.<SECTION>`.
    const SECTION: &'static str;
    /// The section's name in the page title if its Label is missing from both catalogs.
    const PAGE_TITLE: &'static str;

    fn id(&self) -> u64;

    /// The record with its Primary Locale text loaded.
    fn find_with_title(id: u64) -> impl Future<Output = laravel::Result<Self>> + Send;

    /// The title in the Primary Locale: `find_with_title` loads it.
    fn title(&self) -> &str;

    /// The Attached Media the record owns, deleted with it.
    fn attached_media(&self) -> Vec<u64> {
        Vec::new()
    }

    fn delete_record(self) -> impl Future<Output = laravel::Result<()>> + Send;

    /// The Label of the notice for a deletion the section's rules refuse, given the refusal.
    fn refused_deletion(_error: &laravel::Error) -> Option<&'static str> {
        None
    }

    fn authorize_targets(_user: &AdminUser, _ids: &[u64]) -> impl Future<Output = laravel::Result<()>> + Send {
        async { Ok(()) }
    }
}

/// What an Admin Section with a form supplies to the one Create and Edit flow of `handlers::admin::sections`, as an
/// eraCms PHP model does to `AdminPagesController`: its form declaration, its typed input and how it saves one.
///
/// The same input shows a new record (`Default`) and a saved one (`From<&Self>`), as eraCms PHP prepares the form from
/// an empty model or a loaded one.
pub trait AdminForm: AdminSection {
    type Input: ValidatesRequest + DeserializeOwned + Send + Serialize + Default + for<'a> From<&'a Self>;

    /// The fields of a new record, or of the saved `record`.
    fn fields(record: Option<&Self>, actor: &AdminUser)
    -> impl Future<Output = laravel::Result<Vec<FormField>>> + Send;

    /// The values the input alone does not give, such as translated text, relations and what a new record starts from
    /// when it is not the input's `Default`. They win over the input's.
    fn extra_values(_record: Option<&Self>) -> impl Future<Output = laravel::Result<Map<String, Value>>> + Send {
        async { Ok(Map::new()) }
    }

    /// The record's page on the website, for the form's preview.
    fn page_url(&self) -> Option<String> {
        None
    }

    /// Saves a new record, its dependent writes in the same transaction.
    fn create_record(input: Self::Input, actor: &AdminUser) -> impl Future<Output = laravel::Result<Self>> + Send;

    /// Saves the record, its dependent writes in the same transaction.
    fn update_record(self, input: Self::Input, actor: &AdminUser) -> impl Future<Output = laravel::Result<()>> + Send;
}

/// The values the form of a new record, or of the saved `record`, starts from.
pub async fn form_values<S: AdminForm>(record: Option<&S>) -> laravel::Result<Value> {
    let input = record.map(S::Input::from).unwrap_or_default();
    let mut values = serde_json::to_value(input)?;
    for (key, value) in S::extra_values(record).await? {
        values[key] = value;
    }

    Ok(values)
}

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
    /// Whether the field opens, continues or closes a row shared with its neighbours; `None` is a row of its own.
    pub row_item: Option<RowItem>,
    /// The tab of the form page holding the field, as `section` in the PHP field spec.
    pub tab: FormTab,
    /// The Label key of the tip behind the info icon above the label, as `hint` in the PHP field spec.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tip: Option<&'static str>,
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
#[serde(rename_all = "camelCase")]
pub struct ImageCrop {
    /// The key the new crop is posted under.
    pub cropped: &'static str,
    /// What the dropzone lets through, by MIME type.
    pub accept: &'static [&'static str],
    pub extensions: &'static [&'static str],
    pub cropper: Cropper,
    /// The crop the record holds now.
    pub stored: Option<StoredFile>,
}

/// The crop box and the image it gives, as eraCms PHP `DataCropper::clientConfig`.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cropper {
    pub aspect_ratio: f32,
    pub width: u32,
    pub height: u32,
    /// What fills the part of the box the image leaves empty.
    pub fill_color: &'static str,
}

/// eraCms PHP `DataCropper`'s defaults: a white 400 px square.
pub const SQUARE_CROPPER: Cropper = Cropper {
    aspect_ratio: 1.0,
    width: 400,
    height: 400,
    fill_color: "#ffffff",
};

/// What an upload field sends and to where, and the file its record holds.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaUpload {
    pub upload_url: String,
    /// What the dropzone lets through, by MIME type; the server checks the content against `extensions`.
    pub accept: &'static [&'static str],
    pub extensions: &'static [&'static str],
    pub max_kilobytes: usize,
    /// The longest side an image may have, in pixels.
    pub max_dimension: Option<u32>,
    /// The file the record holds now.
    pub stored: Option<StoredFile>,
}

/// A file a record holds, as eraCms PHP `saved-file.blade.php` shows it.
#[derive(Debug, Clone, Serialize)]
pub struct StoredFile {
    pub name: String,
    /// What View opens: the `medium` variant of an image, in the preview dialog, or the file itself, in a new tab.
    pub url: Option<String>,
    /// The `admin` variant of an image, which opens the preview dialog too.
    pub thumbnail: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RelationOption<T = u64> {
    pub value: T,
    pub label: String,
}

/// An entry of the parent tree: `value: None` is the empty entry that puts the record at the root.
#[derive(Debug, Clone, Serialize)]
pub struct TreeOption {
    pub value: Option<u64>,
    pub label: String,
    pub disabled: bool,
}

/// A record as the parent tree places it.
pub struct TreeNode {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub sort: i32,
    pub title: String,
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
    pub fn new(key: &'static str, label: &'static str, kind: FieldKind) -> Self {
        let width = match kind {
            FieldKind::Integer { .. } => Some(SORT_WIDTH),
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
            tab: FormTab::Content,
            tip: None,
            saved_record_only: false,
        }
    }

    pub fn text<T: TextRules>(key: &'static str, label: &'static str, kind: FieldKind, _: &T) -> Self {
        Self {
            required: T::REQUIRED,
            ..Self::new(key, label, kind)
        }
    }

    pub fn integer(key: &'static str, label: &'static str, field: &IntegerField) -> Self {
        let kind = FieldKind::Integer {
            min: field.min,
            max: field.max,
        };
        Self {
            required: field.required,
            ..Self::new(key, label, kind)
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

/// The parent tree of a section's records, as eraCms PHP `AdminTree`: the empty root entry, then each record followed by
/// its children by sort, indented by level.
///
/// The `record` being edited and its descendants stay listed but disabled, so that no cycle can be picked.
pub fn parent_tree(mut nodes: Vec<TreeNode>, record: Option<u64>) -> FieldKind {
    nodes.sort_by_key(|node| (node.sort, node.id));
    let mut children: HashMap<Option<u64>, Vec<&TreeNode>> = HashMap::new();
    for node in &nodes {
        children.entry(node.parent_id).or_default().push(node);
    }

    let mut options = vec![TreeOption {
        value: None,
        label: String::new(),
        disabled: false,
    }];
    // Iterative, so that a deep hierarchy cannot overflow the stack.
    let mut pending: Vec<(&TreeNode, usize, bool)> = children
        .get(&None)
        .into_iter()
        .flatten()
        .rev()
        .map(|node| (*node, 1, false))
        .collect();
    while let Some((node, level, disabled)) = pending.pop() {
        let disabled = disabled || record == Some(node.id);
        options.push(TreeOption {
            value: Some(node.id),
            label: format!("{}{}", tree_separator(level), node.title),
            disabled,
        });
        pending.extend(
            children
                .get(&Some(node.id))
                .into_iter()
                .flatten()
                .rev()
                .map(|child| (*child, level + 1, disabled)),
        );
    }

    FieldKind::ParentTree { options }
}

/// The Coordinates field whose longitude is posted as `lng`, its map loaded with the configured browser key.
pub fn coordinates(lng: &'static str) -> FieldKind {
    FieldKind::Coordinates {
        lng,
        maps_key: laravel::config().section::<GoogleMaps>().browser_key.clone(),
    }
}

/// The upload field `key` of `section`, its stored file read from `media_id`: an image field when its limits take
/// images, a document field otherwise.
pub async fn media_upload(
    section: &str,
    key: &str,
    upload: UploadField,
    media_id: Option<u64>,
) -> laravel::Result<FieldKind> {
    let stored = stored(media_id).await?;

    let field = MediaUpload {
        upload_url: route!(media::store, section, key)?,
        accept: upload.limits.accept,
        extensions: upload.limits.extensions,
        max_kilobytes: upload.limits.max_kilobytes,
        max_dimension: upload.limits.max_dimension,
        stored,
    };

    Ok(match field.max_dimension {
        Some(_) => FieldKind::ImageUpload(field),
        None => FieldKind::DocumentUpload(field),
    })
}

/// The image crop field whose new crop is posted as `cropped`, its stored crop read from `media_id`.
pub async fn image_crop(cropped: &'static str, cropper: Cropper, media_id: Option<u64>) -> laravel::Result<FieldKind> {
    let stored = stored(media_id).await?;

    Ok(FieldKind::ImageCrop(ImageCrop {
        cropped,
        accept: presets::IMAGES.accept,
        extensions: presets::IMAGES.extensions,
        cropper,
        stored,
    }))
}

async fn stored(media_id: Option<u64>) -> laravel::Result<Option<StoredFile>> {
    let media = match media_id {
        Some(id) => Media::find(id).await?,
        None => None,
    };

    match media {
        Some(media) => Ok(Some(stored_file(&media).await?)),
        None => Ok(None),
    }
}

async fn stored_file(media: &Media) -> laravel::Result<StoredFile> {
    let variants = if media.is_image() {
        match media.variant_url(presets::ADMIN).await {
            Some(thumbnail) => media
                .variant_url(presets::MEDIUM)
                .await
                .map(|preview| (thumbnail, preview)),
            None => None,
        }
    } else {
        None
    };
    let (thumbnail, url) = match variants {
        Some((thumbnail, preview)) => (Some(thumbnail), Some(preview)),
        None if media.is_image() => (None, None),
        None => (None, Some(media.url().await?)),
    };

    Ok(StoredFile {
        name: media.name().to_owned(),
        url,
        thumbnail,
    })
}

/// Deeper levels share the deepest indent, so a long chain cannot make the labels grow quadratically.
const MAX_INDENT_LEVEL: usize = 20;

/// `AdminTree::createSeparator`: nothing for a root, then a bar and two underscores per level.
fn tree_separator(level: usize) -> String {
    if level > 1 {
        format!("|{}", "__".repeat(level.min(MAX_INDENT_LEVEL)))
    } else {
        String::new()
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
